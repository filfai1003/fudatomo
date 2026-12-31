//! Servizio "Elimina tutti i dati": regole di business per l'azzeramento
//! completo dei dati personali dell'utente autenticato.

use crate::db::{now_ms, Pool};
use crate::dto::data::WipeDataResponse;
use crate::error::ApiResult;
use crate::models::{User, UserSettings};
use crate::repositories::user_data;

/// Elimina tutti i dati personali dell'utente.
///
/// - **Account ospite**: viene eliminato l'intero account (cascade su progressi,
///   storico, sessioni, impostazioni, dispositivi e token di sessione).
/// - **Account registrato**: vengono azzerati tutti i dati personali, le
///   impostazioni tornano ai valori predefiniti e l'onboarding riparte da zero;
///   l'account (email/password) e la sessione corrente restano attivi.
pub async fn wipe_all_data(pool: &Pool, user: &User) -> ApiResult<WipeDataResponse> {
    let now = now_ms();
    if user.is_guest != 0 {
        let deleted = user_data::delete_guest_user(pool, &user.id).await?;
        return Ok(WipeDataResponse {
            ok: true,
            account_deleted: deleted,
            wiped: true,
        });
    }

    let default_settings = serde_json::to_string(&UserSettings::default())?;
    user_data::wipe_registered_user(pool, &user.id, &default_settings, now).await?;
    Ok(WipeDataResponse {
        ok: true,
        account_deleted: false,
        wiped: true,
    })
}
