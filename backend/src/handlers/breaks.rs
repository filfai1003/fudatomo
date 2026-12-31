use crate::dto::breaks::{BreakRequest, BreakResponse, BreaksResponse};
use crate::dto::common::OkResponse;
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::breaks as breaks_service;
use axum::extract::{Path, State};
use axum::Json;

pub async fn list_breaks(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<BreaksResponse>> {
    let breaks = breaks_service::list_breaks(&state.pool, &auth.user.id).await?;
    Ok(Json(BreaksResponse { breaks }))
}

pub async fn create_break(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<BreakRequest>,
) -> ApiResult<Json<BreakResponse>> {
    body.validate()?;
    let res = breaks_service::create_break(&state.pool, &auth.user.id, &body).await?;
    Ok(Json(res))
}

pub async fn delete_break(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<OkResponse>> {
    breaks_service::delete_break(&state.pool, &auth.user.id, &id).await?;
    Ok(Json(OkResponse { ok: true }))
}
