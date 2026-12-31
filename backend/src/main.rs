use fudatomo::config::{Config, Dialect};
use fudatomo::routes::{self, AppState};
use fudatomo::db;
use fudatomo::services::seed;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,tower_http=warn,sqlx=warn")),
        )
        .init();

    let config = Config::from_env_and_args();

    // Prepara la cartella del database SQLite se necessario.
    if config.dialect == Dialect::Sqlite && !config.database_url.contains(":memory:") {
        let path_part = config
            .database_url
            .trim_start_matches("sqlite://")
            .trim_start_matches("sqlite:")
            .split('?')
            .next()
            .unwrap_or("");
        if !path_part.is_empty() && path_part != ":memory:" {
            if let Some(parent) = std::path::Path::new(path_part).parent() {
                if !parent.as_os_str().is_empty() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("Impossibile creare la cartella del database {}: {e}", parent.display());
                        std::process::exit(1);
                    }
                }
            }
        }
    }

    let pool = match db::connect(&config).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Connessione al database fallita: {e}");
            std::process::exit(1);
        }
    };

    match db::migrate(&pool, config.dialect).await {
        Ok(applied) => {
            if !applied.is_empty() {
                tracing::info!("Migrazioni applicate: {:?}", applied);
            }
        }
        Err(e) => {
            eprintln!("Migrazione fallita: {e}");
            std::process::exit(1);
        }
    }

    match seed::seed_content(&pool).await {
        Ok(report) => {
            if report.seeded {
                tracing::info!(
                    "Contenuti iniziali creati: {} mazzi, {} carte ({} vocaboli, {} grammatica), {} componenti kana, {} combinazioni",
                    report.decks, report.cards, report.vocab, report.grammar, report.components, report.combinations
                );
            } else {
                tracing::info!("Contenuti già presenti: {} mazzi, {} carte", report.decks, report.cards);
            }
        }
        Err(e) => {
            eprintln!("Seeding fallito: {e}");
            std::process::exit(1);
        }
    }

    let state = AppState {
        pool,
        config: Arc::new(config.clone()),
        dialect: config.dialect,
    };
    let app = routes::router(state);
    let addr = format!("{}:{}", config.host, config.port);
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Impossibile aprire {addr}: {e}");
            std::process::exit(1);
        }
    };
    tracing::info!("Fudatomo in ascolto su http://{addr} (database: {:?})", config.dialect);
    if let Some(dir) = &config.static_dir {
        tracing::info!("Frontend statico servito da {}", dir.display());
    }
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            tracing::info!("Arresto richiesto");
        })
        .await
        .unwrap_or_else(|e| eprintln!("Errore del server: {e}"));
}
