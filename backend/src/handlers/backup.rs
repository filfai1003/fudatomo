use crate::dto::backup::{BackupResponse, RestoreResponse};
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::backup as backup_service;
use axum::extract::State;
use axum::Json;

pub async fn backup(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<BackupResponse>> {
    let res = backup_service::export_backup(&state.pool, &auth.user.id).await?;
    Ok(Json(res))
}

pub async fn restore(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<Json<RestoreResponse>> {
    let res = backup_service::import_backup(&state.pool, &auth.user.id, &body).await?;
    Ok(Json(res))
}
