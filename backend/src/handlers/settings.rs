use crate::dto::settings::{PutSettingsRequest, SettingsResponse};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::models::UserSettings;
use crate::routes::AppState;
use crate::services::settings as settings_service;
use axum::extract::State;
use axum::Json;

pub async fn get_settings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<UserSettings>> {
    let settings = settings_service::get_settings(&state.pool, &auth.user.id).await?;
    Ok(Json(settings))
}

pub async fn put_settings(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<PutSettingsRequest>,
) -> ApiResult<Json<SettingsResponse>> {
    body.validate()?;
    let res = settings_service::update_settings(
        &state.pool,
        &auth.user.id,
        body.settings,
        body.base_version,
    )
    .await?;
    Ok(Json(res))
}
