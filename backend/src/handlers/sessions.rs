use crate::dto::sessions::{
    ActiveSessionResponse, AnswerRequest, AnswerResponse, CreateSessionRequest, SessionView,
};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::session as session_service;
use axum::extract::{Path, State};
use axum::Json;

pub async fn create_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateSessionRequest>,
) -> ApiResult<Json<SessionView>> {
    body.validate()?;
    let res = session_service::create_session(&state.pool, &auth.user, &body).await?;
    Ok(Json(res))
}

pub async fn active_session(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<ActiveSessionResponse>> {
    let res = session_service::active_session(&state.pool, &auth.user.id).await?;
    Ok(Json(res))
}

pub async fn answer(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<AnswerRequest>,
) -> ApiResult<Json<AnswerResponse>> {
    body.validate()?;
    let res = session_service::answer(&state.pool, &auth.user.id, &id, &body).await?;
    Ok(Json(res))
}

pub async fn pause(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<SessionView>> {
    Ok(Json(session_service::pause(&state.pool, &auth.user.id, &id).await?))
}

pub async fn resume(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<SessionView>> {
    Ok(Json(session_service::resume(&state.pool, &auth.user.id, &id).await?))
}

pub async fn finish(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<SessionView>> {
    Ok(Json(session_service::finish(&state.pool, &auth.user.id, &id).await?))
}

pub async fn undo(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<SessionView>> {
    Ok(Json(session_service::undo(&state.pool, &auth.user.id, &id).await?))
}

pub async fn abandon(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<SessionView>> {
    Ok(Json(session_service::abandon(&state.pool, &auth.user.id, &id).await?))
}
