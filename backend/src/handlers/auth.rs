use crate::dto::auth::{AuthResponse, GuestRequest, LoginRequest, MeResponse, RegisterRequest};
use crate::dto::common::{OkResponse, PublicUser};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::{auth as auth_service, settings as settings_service};
use axum::extract::State;
use axum::http::header::AUTHORIZATION;
use axum::http::HeaderMap;
use axum::Json;

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RegisterRequest>,
) -> ApiResult<Json<AuthResponse>> {
    body.validate()?;
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let res = auth_service::register(&state.pool, &state.config, &body, token).await?;
    Ok(Json(res))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> ApiResult<Json<AuthResponse>> {
    body.validate()?;
    let res = auth_service::login(&state.pool, &state.config, &body).await?;
    Ok(Json(res))
}

pub async fn guest(
    State(state): State<AppState>,
    Json(body): Json<GuestRequest>,
) -> ApiResult<Json<AuthResponse>> {
    body.validate()?;
    let res = auth_service::guest(&state.pool, &state.config, &body).await?;
    Ok(Json(res))
}

pub async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<OkResponse>> {
    auth_service::delete_auth_session(&state.pool, &auth.token).await?;
    Ok(Json(OkResponse { ok: true }))
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<MeResponse>> {
    let settings = settings_service::get_settings(&state.pool, &auth.user.id).await?;
    Ok(Json(MeResponse {
        user: PublicUser::from(&auth.user),
        settings,
    }))
}
