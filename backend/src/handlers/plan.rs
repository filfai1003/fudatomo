use crate::db::now_ms;
use crate::dto::plan::{PlanQuery, PlanResponse};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::stats as stats_service;
use axum::extract::{Query, State};
use axum::Json;

pub async fn plan(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<PlanQuery>,
) -> ApiResult<Json<PlanResponse>> {
    q.validate()?;
    let res = stats_service::plan_report(&state.pool, &auth.user.id, q.days, now_ms()).await?;
    Ok(Json(res))
}
