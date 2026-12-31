use crate::dto::sync::{
    ConflictsResponse, PullQuery, PushRequest, ResolveRequest, ResolveResponse, SyncPullResponse,
    SyncPushResponse,
};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::sync as sync_service;
use axum::extract::{Path, Query, State};
use axum::Json;

pub async fn push(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<PushRequest>,
) -> ApiResult<Json<SyncPushResponse>> {
    body.validate()?;
    let res = sync_service::push(&state.pool, &auth.user.id, &body).await?;
    Ok(Json(res))
}

pub async fn pull(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<PullQuery>,
) -> ApiResult<Json<SyncPullResponse>> {
    q.validate()?;
    let res = sync_service::pull(&state.pool, &auth.user.id, &q).await?;
    Ok(Json(res))
}

pub async fn conflicts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<ConflictsResponse>> {
    let res = sync_service::conflicts(&state.pool, &auth.user.id).await?;
    Ok(Json(res))
}

pub async fn resolve_conflict(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<ResolveRequest>,
) -> ApiResult<Json<ResolveResponse>> {
    body.validate()?;
    let res =
        sync_service::resolve_conflict(&state.pool, &auth.user.id, &id, &body.resolution).await?;
    Ok(Json(res))
}
