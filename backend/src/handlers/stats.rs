use crate::db::now_ms;
use crate::dto::stats::{ProgressOverviewResponse, StatsResponse};
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::stats as stats_service;
use axum::extract::State;
use axum::Json;

pub async fn stats(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<StatsResponse>> {
    let res = stats_service::stats_report(&state.pool, &auth.user.id, now_ms()).await?;
    Ok(Json(res))
}

pub async fn progress_overview(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<ProgressOverviewResponse>> {
    let res = stats_service::progress_overview(&state.pool, &auth.user.id, now_ms()).await?;
    Ok(Json(res))
}
