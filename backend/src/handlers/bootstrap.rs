use crate::dto::bootstrap::BootstrapResponse;
use crate::error::ApiResult;
use crate::middleware::AuthUser;
use crate::routes::AppState;
use crate::services::bootstrap as bootstrap_service;
use axum::extract::State;
use axum::Json;

pub async fn bootstrap(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<BootstrapResponse>> {
    let res = bootstrap_service::bootstrap(&state.pool, &auth.user).await?;
    Ok(Json(res))
}
