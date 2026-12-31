use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    Sqlite,
    Postgres,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub dialect: Dialect,
    pub database_url: String,
    pub host: String,
    pub port: u16,
    /// Cartella dei file statici del frontend (build Vite). Se assente, solo API.
    pub static_dir: Option<PathBuf>,
    /// Durata delle sessioni di autenticazione (giorni).
    pub session_ttl_days: i64,
    /// Origini CORS consentite (vuoto = stessa origine / qualsiasi in sviluppo).
    pub cors_origin: Option<String>,
}

impl Config {
    /// Costruisce la configurazione da variabili d'ambiente e argomenti CLI.
    ///
    /// Variabili: `DATABASE_URL`, `FUDATOMO_DB` (sqlite|postgres), `HOST`, `PORT`,
    /// `STATIC_DIR`, `SESSION_TTL_DAYS`, `CORS_ORIGIN`.
    pub fn from_env_and_args() -> Self {
        let mut args = std::env::args().skip(1);
        let mut database_url = std::env::var("DATABASE_URL").ok();
        let mut db_kind = std::env::var("FUDATOMO_DB").ok();
        let mut static_dir = std::env::var("STATIC_DIR").ok().map(PathBuf::from);
        let mut host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
        let mut port: u16 = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--db" => db_kind = args.next(),
                "--database-url" => database_url = args.next(),
                "--static-dir" => static_dir = args.next().map(PathBuf::from),
                "--host" => host = args.next().unwrap_or(host),
                "--port" => {
                    if let Some(p) = args.next().and_then(|p| p.parse().ok()) {
                        port = p;
                    }
                }
                _ => {}
            }
        }

        let dialect = match db_kind.as_deref() {
            Some("postgres") | Some("postgresql") | Some("pg") => Dialect::Postgres,
            _ => {
                if database_url
                    .as_deref()
                    .map(|u| u.starts_with("postgres"))
                    .unwrap_or(false)
                {
                    Dialect::Postgres
                } else {
                    Dialect::Sqlite
                }
            }
        };

        let database_url = database_url.unwrap_or_else(|| match dialect {
            Dialect::Sqlite => "sqlite://data/fudatomo.db?mode=rwc".to_string(),
            Dialect::Postgres => "postgres://fudatomo:fudatomo@localhost:5432/fudatomo".to_string(),
        });

        let session_ttl_days = std::env::var("SESSION_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);

        Self {
            dialect,
            database_url,
            host,
            port,
            static_dir,
            session_ttl_days,
            cors_origin: std::env::var("CORS_ORIGIN").ok(),
        }
    }

    pub fn for_tests() -> Self {
        Self {
            dialect: Dialect::Sqlite,
            database_url: "sqlite::memory:".into(),
            host: "127.0.0.1".into(),
            port: 0,
            static_dir: None,
            session_ttl_days: 30,
            cors_origin: None,
        }
    }
}
