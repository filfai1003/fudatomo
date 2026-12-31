use crate::dto::placement::{
    PlacementSampleQuery, PlacementSampleResponse, PlacementSubmitRequest, PlacementSubmitResponse,
};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::placement as placement_service;
use axum::extract::{Query, State};
use axum::Json;

pub async fn placement_sample(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(q): Query<PlacementSampleQuery>,
) -> ApiResult<Json<PlacementSampleResponse>> {
    let res = placement_service::placement_sample(&state.pool, q.level.as_deref()).await?;
    Ok(Json(res))
}

pub async fn placement_submit(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<PlacementSubmitRequest>,
) -> ApiResult<Json<PlacementSubmitResponse>> {
    body.validate()?;
    let res = placement_service::placement_submit(&state.pool, &auth.user.id, &body).await?;
    Ok(Json(res))
}
