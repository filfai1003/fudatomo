//! Middleware e livelli trasversali: estrazione dell'utente autenticato,
//! CORS e tracing.
//!
//! Tutti gli handler protetti ricevono [`AuthUser`], che risolve il bearer token
//! in una sessione valida e nell'utente proprietario. Le regole di visibilità
//! sono "solo i propri dati": ogni servizio/repository filtra per `user.id`.

pub mod auth;

pub use auth::AuthUser;

use crate::config::Config;
use axum::extract::Request;
use axum::http::header::CACHE_CONTROL;
use axum::http::HeaderValue;
use axum::middleware::{from_fn, Next};
use axum::response::Response;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

/// Costruisce il layer CORS a partire dalla configurazione.
pub fn cors_layer(config: &Config) -> CorsLayer {
    match &config.cors_origin {
        Some(origin) if !origin.is_empty() => CorsLayer::new()
            .allow_origin(
                origin
                    .parse::<HeaderValue>()
                    .unwrap_or(HeaderValue::from_static("*")),
            )
            .allow_methods(Any)
            .allow_headers(Any),
        _ => CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any),
    }
}

/// Header di cache coerenti con il ciclo di vita dell'app:
/// - `/assets/*` (bundle con hash): immutabili per un anno;
/// - `/api/*`: nessuna cache;
/// - tutto il resto (index.html, manifest, rotte SPA): `no-cache`, così il
///   browser rivalida sempre la shell e non mostra mai una versione vecchia.
pub async fn cache_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let mut res = next.run(req).await;
    let value = if path.starts_with("/api/") {
        "no-store"
    } else if path.starts_with("/assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    if let Ok(v) = HeaderValue::from_str(value) {
        res.headers_mut().insert(CACHE_CONTROL, v);
    }
    res
}

/// Applica i layer trasversali (cache header, tracing HTTP, CORS) al router.
pub fn apply_layers(router: axum::Router, config: &Config) -> axum::Router {
    router
        .layer(from_fn(cache_headers))
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer(config))
}
