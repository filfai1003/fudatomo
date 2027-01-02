//! Autenticazione e account: password Argon2, token opachi (solo l'hash SHA-256
//! è salvato nel database), registrazione, login, account ospite e dispositivi.

use crate::config::Config;
use crate::db::{now_ms, Pool};
use crate::dto::auth::{AuthResponse, GuestRequest, LoginRequest, RegisterRequest};
use crate::dto::common::PublicUser;
use crate::error::{ApiError, ApiResult};
use crate::models::{User, UserSettings};
use crate::repositories::{auth_sessions, devices, settings, users};
use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use rand::RngCore;
use sha2::{Digest, Sha256};

pub fn hash_password(password: &str) -> ApiResult<String> {
    if password.len() < 8 {
        return Err(ApiError::bad_request(
            "La password deve avere almeno 8 caratteri",
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| ApiError::internal("hash della password fallito"))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

/// Crea una sessione di autenticazione e restituisce il token in chiaro.
pub async fn create_auth_session(
    pool: &Pool,
    config: &Config,
    user_id: &str,
    device_id: Option<&str>,
) -> ApiResult<String> {
    let token = random_token();
    let now = now_ms();
    let expires = now + config.session_ttl_days * 24 * 60 * 60 * 1000;
    auth_sessions::insert(pool, &hash_token(&token), user_id, now, expires, device_id).await?;
    Ok(token)
}

pub async fn delete_auth_session(pool: &Pool, token: &str) -> ApiResult<()> {
    auth_sessions::delete_by_token_hash(pool, &hash_token(token)).await
}

pub async fn user_from_token(pool: &Pool, token: &str) -> ApiResult<User> {
    let now = now_ms();
    let user_id = auth_sessions::user_id_by_token_hash(pool, &hash_token(token), now)
        .await?
        .ok_or_else(|| ApiError::unauthorized("Sessione non valida o scaduta"))?;
    users::find_by_id(pool, &user_id)
        .await?
        .ok_or_else(|| ApiError::unauthorized("Utente non trovato"))
}

/// Registra o aggiorna un dispositivo associato all'utente.
pub async fn touch_device(
    pool: &Pool,
    user_id: &str,
    device_id: &str,
    name: &str,
) -> ApiResult<()> {
    let now = now_ms();
    if devices::exists(pool, device_id).await? {
        devices::update_last_seen(pool, device_id, user_id, now).await?;
    } else {
        devices::insert(pool, device_id, user_id, name, now).await?;
    }
    Ok(())
}

/// Crea un account (studente o ospite) con impostazioni di default.
pub async fn register_user(
    pool: &Pool,
    email: &str,
    password: &str,
    display_name: &str,
    is_guest: bool,
) -> ApiResult<User> {
    let email = email.trim().to_lowercase();
    if !is_guest && (!email.contains('@') || email.len() < 5) {
        return Err(ApiError::bad_request("Email non valida"));
    }
    if !is_guest && users::find_id_by_email(pool, &email).await?.is_some() {
        return Err(ApiError::conflict("Esiste già un account con questa email"));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = now_ms();
    let hash = if is_guest {
        None
    } else {
        Some(hash_password(password)?)
    };
    let email_opt = if is_guest { None } else { Some(email) };
    let settings_json = serde_json::to_string(&UserSettings::default())?;

    let mut tx = pool.begin().await?;
    users::insert(&mut *tx, &id, &email_opt, display_name, &hash, is_guest, now).await?;
    settings::insert(&mut *tx, &id, &settings_json, 1, now).await?;
    settings::insert_default_preferences(&mut *tx, &id, now).await?;
    tx.commit().await?;

    users::find_by_id(pool, &id)
        .await?
        .ok_or_else(|| ApiError::internal("utente appena creato non trovato"))
}

fn public_user(user: &User) -> PublicUser {
    PublicUser::from(user)
}

/// Trasforma un ospite in account registrato mantenendo id, progressi e impostazioni.
async fn upgrade_guest(
    pool: &Pool,
    guest: &User,
    email: &str,
    password: &str,
    display_name: &str,
) -> ApiResult<User> {
    let email = email.trim().to_lowercase();
    if !email.contains('@') || email.len() < 5 {
        return Err(ApiError::bad_request("Email non valida"));
    }
    if users::find_id_by_email(pool, &email).await?.is_some() {
        return Err(ApiError::conflict("Esiste già un account con questa email"));
    }
    let hash = hash_password(password)?;
    users::upgrade_guest(pool, &guest.id, &email, display_name, &hash, now_ms()).await?;
    users::find_by_id(pool, &guest.id)
        .await?
        .ok_or_else(|| ApiError::internal("utente non trovato dopo l'aggiornamento"))
}

/// Registrazione. Con il token di un ospite (`guest_token`) l'account eredita i suoi dati.
pub async fn register(
    pool: &Pool,
    config: &Config,
    req: &RegisterRequest,
    guest_token: Option<&str>,
) -> ApiResult<AuthResponse> {
    let display_name = if req.display_name.trim().is_empty() {
        req.email
            .split('@')
            .next()
            .unwrap_or("Studente")
            .to_string()
    } else {
        req.display_name.trim().chars().take(60).collect()
    };
    let guest = match guest_token {
        Some(t) => user_from_token(pool, t).await.ok().filter(|u| u.is_guest != 0),
        None => None,
    };
    let user = match &guest {
        Some(g) => upgrade_guest(pool, g, &req.email, &req.password, &display_name).await?,
        None => register_user(pool, &req.email, &req.password, &display_name, false).await?,
    };
    if let (Some(_), Some(t)) = (&guest, guest_token) {
        delete_auth_session(pool, t).await?;
    }
    let token =
        create_auth_session(pool, config, &user.id, req.device_id.as_deref()).await?;
    if let Some(dev) = &req.device_id {
        touch_device(pool, &user.id, dev, "Dispositivo").await?;
    }
    Ok(AuthResponse {
        token,
        user: public_user(&user),
    })
}

pub async fn login(pool: &Pool, config: &Config, req: &LoginRequest) -> ApiResult<AuthResponse> {
    let email = req.email.trim().to_lowercase();
    let user = users::find_by_email(pool, &email)
        .await?
        .ok_or_else(|| ApiError::unauthorized("Email o password non corretti"))?;
    let hash = user
        .password_hash
        .clone()
        .ok_or_else(|| ApiError::unauthorized("Questo account non ha una password"))?;
    if !verify_password(&req.password, &hash) {
        return Err(ApiError::unauthorized("Email o password non corretti"));
    }
    let token =
        create_auth_session(pool, config, &user.id, req.device_id.as_deref()).await?;
    if let Some(dev) = &req.device_id {
        touch_device(pool, &user.id, dev, "Dispositivo").await?;
    }
    Ok(AuthResponse {
        token,
        user: public_user(&user),
    })
}

pub async fn guest(pool: &Pool, config: &Config, req: &GuestRequest) -> ApiResult<AuthResponse> {
    let name = if req.display_name.trim().is_empty() {
        "Studente".to_string()
    } else {
        req.display_name.trim().chars().take(60).collect()
    };
    let user = register_user(pool, "", "", &name, true).await?;
    let token =
        create_auth_session(pool, config, &user.id, req.device_id.as_deref()).await?;
    if let Some(dev) = &req.device_id {
        touch_device(pool, &user.id, dev, "Dispositivo locale").await?;
    }
    Ok(AuthResponse {
        token,
        user: public_user(&user),
    })
}
