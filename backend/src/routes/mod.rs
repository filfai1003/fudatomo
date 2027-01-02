//! Costruzione del router Axum e tabella delle rotte REST.
//!
//! Flusso: `routes -> middleware -> handlers -> services -> repositories -> database`.

use crate::config::{Config, Dialect};
use crate::db::Pool;
use crate::handlers;
use crate::middleware;
use axum::routing::{delete, get, post};
use axum::Router;
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool,
    pub config: Arc<Config>,
    pub dialect: Dialect,
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(handlers::health::health))
        // Autenticazione
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/guest", post(handlers::auth::guest))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/me", get(handlers::auth::me))
        // Stato applicativo
        .route("/bootstrap", get(handlers::bootstrap::bootstrap))
        .route(
            "/settings",
            get(handlers::settings::get_settings).put(handlers::settings::put_settings),
        )
        .route("/onboarding", post(handlers::onboarding::onboarding))
        .route(
            "/placement/sample",
            get(handlers::placement::placement_sample),
        )
        .route(
            "/placement/submit",
            post(handlers::placement::placement_submit),
        )
        .route("/plan", get(handlers::plan::plan))
        .route("/stats", get(handlers::stats::stats))
        .route("/progress", get(handlers::stats::progress_overview))
        // Sessioni di studio
        .route(
            "/sessions",
            post(handlers::sessions::create_session),
        )
        .route("/sessions/active", get(handlers::sessions::active_session))
        .route("/sessions/{id}/answer", post(handlers::sessions::answer))
        .route("/sessions/{id}/pause", post(handlers::sessions::pause))
        .route("/sessions/{id}/resume", post(handlers::sessions::resume))
        .route("/sessions/{id}/undo", post(handlers::sessions::undo))
        .route("/sessions/{id}/finish", post(handlers::sessions::finish))
        .route(
            "/sessions/{id}/abandon",
            post(handlers::sessions::abandon),
        )
        // Sincronizzazione
        .route("/sync/push", post(handlers::sync::push))
        .route("/sync/pull", get(handlers::sync::pull))
        .route("/sync/conflicts", get(handlers::sync::conflicts))
        .route(
            "/sync/conflicts/{id}/resolve",
            post(handlers::sync::resolve_conflict),
        )
        // Pause, giorni leggeri, modalità intensiva
        .route(
            "/breaks",
            get(handlers::breaks::list_breaks).post(handlers::breaks::create_break),
        )
        .route("/breaks/{id}", delete(handlers::breaks::delete_break))
        // Motori esposti (diagnosi kana, verifica scrittura)
        .route(
            "/engines/kana/diagnose",
            post(handlers::engines::kana_diagnose),
        )
        .route(
            "/engines/writing/check",
            post(handlers::engines::writing_check),
        )
        // Backup e ripristino
        .route("/backup", get(handlers::backup::backup))
        .route("/restore", post(handlers::backup::restore))
        // Eliminazione di tutti i dati personali (conferma obbligatoria)
        .route("/account/wipe", post(handlers::data::wipe_data))
        .with_state(state.clone());

    let mut app = Router::new().nest("/api", api);

    if let Some(dir) = &state.config.static_dir {
        let index = dir.join("index.html");
        // SPA: i file statici esistenti vengono serviti, altrimenti index.html.
        app = app.fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)));
    }

    middleware::apply_layers(app, &state.config)
}
