use crate::dto::onboarding::{OnboardingRequest, OnboardingResponse};
use crate::dto::Validate;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::onboarding as onboarding_service;
use axum::extract::State;
use axum::Json;

pub async fn onboarding(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<OnboardingRequest>,
) -> ApiResult<Json<OnboardingResponse>> {
    body.validate()?;
    let res = onboarding_service::onboarding(&state.pool, &auth.user, &body).await?;
    Ok(Json(res))
}
