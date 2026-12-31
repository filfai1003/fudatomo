//! Impostazioni utente: lettura normalizzata, salvataggio versionato,
//! rilevamento dei conflitti e riallineamento della lingua madre.

use crate::db::{now_ms, Pool};
use crate::dto::settings::SettingsResponse;
use crate::error::ApiResult;
use crate::models::UserSettings;
use crate::repositories::{settings, sync_conflicts, users};
use serde_json::json;

pub async fn get_settings(pool: &Pool, user_id: &str) -> ApiResult<UserSettings> {
    let settings = match settings::get_json(pool, user_id).await? {
        Some(json) => serde_json::from_str::<UserSettings>(&json).unwrap_or_default(),
        None => UserSettings::default(),
    };
    Ok(settings.sanitized())
}

pub async fn save_settings(
    pool: &Pool,
    user_id: &str,
    settings: &UserSettings,
) -> ApiResult<i64> {
    let settings = settings.clone().sanitized();
    let now = now_ms();
    let json = serde_json::to_string(&settings)?;
    match settings::get_version(pool, user_id).await? {
        Some(version) => {
            settings::update(pool, user_id, &json, version + 1, now).await?;
            Ok(version + 1)
        }
        None => {
            settings::insert(pool, user_id, &json, 1, now).await?;
            Ok(1)
        }
    }
}

/// Aggiorna le impostazioni con controllo ottimistico di versione.
///
/// Se `base_version` non coincide con la versione corrente registra un
/// conflitto `server_wins` e riallinea la lingua madre sull'utente.
pub async fn update_settings(
    pool: &Pool,
    user_id: &str,
    incoming: UserSettings,
    base_version: Option<i64>,
) -> ApiResult<SettingsResponse> {
    let settings = incoming.sanitized();
    let current_version = settings::get_version(pool, user_id).await?.unwrap_or(0);
    let mut conflict = false;
    if let Some(bv) = base_version {
        if bv != current_version {
            conflict = true;
            let now = now_ms();
            sync_conflicts::insert(
                pool,
                &uuid::Uuid::new_v4().to_string(),
                user_id,
                "settings",
                user_id,
                bv,
                current_version,
                "server_wins",
                &json!({"reason": "Impostazioni modificate da un altro dispositivo", "resolution": "server_wins"}).to_string(),
                now,
            )
            .await?;
        }
    }
    let version = save_settings(pool, user_id, &settings).await?;
    // Riallinea la lingua madre sull'utente (eventuali errori non bloccano la risposta).
    let _ = users::update_mother_tongue(pool, user_id, &settings.mother_tongue, now_ms()).await;
    Ok(SettingsResponse {
        settings,
        version,
        conflict,
    })
}
