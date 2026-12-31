use crate::config::Dialect;
use crate::dto::health::HealthResponse;
use crate::routes::AppState;
use axum::extract::State;
use axum::Json;

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    let ok = crate::db::ping(&state.pool).await;
    Json(HealthResponse {
        status: if ok { "ok" } else { "degraded" }.to_string(),
        service: "fudatomo".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        dialect: match state.dialect {
            Dialect::Sqlite => "sqlite",
            Dialect::Postgres => "postgres",
        }
        .to_string(),
        database: ok,
    })
}
