use crate::error::{ApiError, ApiResult};
use crate::models::User;
use crate::routes::AppState;
use crate::services::auth::user_from_token;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

/// Estrattore Axum: estrae l'utente autenticato dal bearer token.
pub struct AuthUser {
    pub user: User,
    pub token: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("Token di autenticazione mancante"))?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::unauthorized("Formato del token non valido"))?
            .trim()
            .to_string();
        let user: User = user_from_token(&state.pool, &token).await?;
        Ok(AuthUser { user, token })
    }
}

/// Garantisce che l'id richiesto coincida con quello dell'utente autenticato.
#[allow(dead_code)]
pub fn ensure_owner(user: &AuthUser, requested_user_id: &str) -> ApiResult<()> {
    if user.user.id != requested_user_id {
        return Err(ApiError::forbidden("Accesso ai dati di un altro utente non consentito"));
    }
    Ok(())
}
