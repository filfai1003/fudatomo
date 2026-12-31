use crate::dto::data::{WipeDataRequest, WipeDataResponse};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::data as data_service;
use axum::extract::State;
use axum::Json;

/// `POST /api/account/wipe` — elimina tutti i dati personali dell'utente.
/// Richiede la conferma esplicita (`confirm: "ELIMINA"`).
pub async fn wipe_data(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<WipeDataRequest>,
) -> ApiResult<Json<WipeDataResponse>> {
    body.validate()?;
    let res = data_service::wipe_all_data(&state.pool, &auth.user).await?;
    Ok(Json(res))
}
