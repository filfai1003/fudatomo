//! Accesso ai dati tramite `sqlx::Any`: la stessa logica applicativa e le stesse
//! query (`?` come segnaposto) funzionano su SQLite e PostgreSQL.

use crate::config::{Config, Dialect};
use crate::error::{ApiError, ApiResult};
use sqlx::any::{install_default_drivers, AnyPoolOptions};
use sqlx::AnyPool;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

pub type Pool = AnyPool;

/// Dialetto attivo del processo: 0 = SQLite, 1 = PostgreSQL.
/// `sqlx::Any` non traduce i segnaposto `?` in `$1, $2, ...`: lo facciamo noi
/// al momento dell'esecuzione della query.
static ACTIVE_DIALECT: AtomicU8 = AtomicU8::new(0);

pub fn set_active_dialect(d: Dialect) {
    let v = match d {
        Dialect::Sqlite => 0,
        Dialect::Postgres => 1,
    };
    ACTIVE_DIALECT.store(v, Ordering::SeqCst);
}

pub fn is_postgres() -> bool {
    ACTIVE_DIALECT.load(Ordering::SeqCst) == 1
}

/// Converte i segnaposto `?` in `$1, $2, ...` quando il dialetto è PostgreSQL,
/// lasciando intatti quelli dentro stringhe SQL `'...'` (con escape `''`) e
/// identificatori tra virgolette `"..."`. Su SQLite restituisce la query com'è.
pub fn rewrite_placeholders(query: &str, postgres: bool) -> String {
    if !postgres {
        return query.to_string();
    }
    let mut out = String::with_capacity(query.len() + 16);
    let mut chars = query.chars().peekable();
    let mut in_single = false;
    let mut in_double = false;
    let mut idx = 0usize;
    while let Some(c) = chars.next() {
        if in_single {
            out.push(c);
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    out.push(chars.next().unwrap());
                } else {
                    in_single = false;
                }
            }
            continue;
        }
        if in_double {
            out.push(c);
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    out.push(chars.next().unwrap());
                } else {
                    in_double = false;
                }
            }
            continue;
        }
        match c {
            '\'' => {
                in_single = true;
                out.push(c);
            }
            '"' => {
                in_double = true;
                out.push(c);
            }
            '?' => {
                idx += 1;
                out.push('$');
                out.push_str(&idx.to_string());
            }
            _ => out.push(c),
        }
    }
    out
}

/// Restituisce la query con i segnaposto adattati al dialetto attivo.
pub fn sql(query: &str) -> String {
    rewrite_placeholders(query, is_postgres())
}

pub const SQLITE_MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../migrations/sqlite/001_init.sql")),
    ("002_new_cards_defaults", include_str!("../migrations/sqlite/002_new_cards_defaults.sql")),
];
pub const POSTGRES_MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../migrations/postgres/001_init.sql")),
    ("002_new_cards_defaults", include_str!("../migrations/postgres/002_new_cards_defaults.sql")),
];

/// Crea il pool di connessioni. La cartella del database SQLite viene preparata
/// da `main` prima di chiamare questa funzione.
pub async fn connect(config: &Config) -> ApiResult<Pool> {
    install_default_drivers();
    set_active_dialect(config.dialect);

    let max_connections = match config.dialect {
        Dialect::Sqlite => {
            if config.database_url.contains(":memory:") {
                1
            } else {
                5
            }
        }
        Dialect::Postgres => 10,
    };

    let pool = AnyPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(10))
        .idle_timeout(Duration::from_secs(600))
        .connect(&config.database_url)
        .await
        .map_err(|e| ApiError::internal(format!("connessione al database fallita: {e}")))?;

    Ok(pool)
}

/// Applica in transazione le migrazioni versionate non ancora applicate.
pub async fn migrate(pool: &Pool, dialect: Dialect) -> ApiResult<Vec<String>> {
    let migrations = match dialect {
        Dialect::Sqlite => SQLITE_MIGRATIONS,
        Dialect::Postgres => POSTGRES_MIGRATIONS,
    };

    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS schema_migrations (\n \
           version TEXT PRIMARY KEY,\n \
           applied_at BIGINT NOT NULL\n \
         )",
    )
    .execute(pool)
    .await?;

    let mut applied_now = Vec::new();
    for (version, sql_text) in migrations {
        let already: Option<(String,)> =
            sqlx::query_as(&sql("SELECT version FROM schema_migrations WHERE version = ?"))
                .bind(*version)
                .fetch_optional(pool)
                .await?;
        if already.is_some() {
            continue;
        }
        let mut tx = pool.begin().await?;
        // Il driver `Any` su PostgreSQL non esegue più istruzioni in un'unica
        // chiamata: applichiamo ogni istruzione separatamente nella stessa
        // transazione (funziona anche su SQLite).
        for (idx, stmt) in split_sql_statements(sql_text).into_iter().enumerate() {
            sqlx::raw_sql(&stmt).execute(&mut *tx).await.map_err(|e| {
                let snippet: String = stmt.chars().take(140).collect();
                tracing::error!("migration {version} statement #{idx} failed: {e} :: {snippet}");
                eprintln!("[fudatomo] migration {version} statement #{idx} failed: {e} :: {snippet}");
                ApiError::internal(format!("migrazione {version} fallita: {e}"))
            })?;
        }
        sqlx::query(&sql("INSERT INTO schema_migrations (version, applied_at) VALUES (?, ?)"))
            .bind(*version)
            .bind(now_ms())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        applied_now.push(version.to_string());
    }
    Ok(applied_now)
}

/// Divide un file di migrazione in singole istruzioni SQL separate da `;`,
/// ignorando righe vuote e commenti `--`. Le migrazioni non contengono
/// funzioni/trigger con `;` interni, quindi la divisione per fine riga è sicura.
pub fn split_sql_statements(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in sql.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("--") {
            continue;
        }
        cur.push_str(line);
        cur.push('\n');
        if trimmed.ends_with(';') {
            let stmt = cur.trim().trim_end_matches(';').trim().to_string();
            if !stmt.is_empty() {
                out.push(stmt);
            }
            cur.clear();
        }
    }
    let rest = cur.trim().trim_end_matches(';').trim().to_string();
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Data corrente in formato YYYY-MM-DD.
pub fn today_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

pub fn date_from_ms(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .unwrap_or_else(chrono::Utc::now)
        .format("%Y-%m-%d")
        .to_string()
}

/// Utilità per i test: pool SQLite in memoria con migrazioni applicate.
pub async fn test_pool() -> Pool {
    let cfg = Config::for_tests();
    let pool = connect(&cfg).await.expect("connect sqlite memory");
    migrate(&pool, Dialect::Sqlite).await.expect("migrate");
    pool
}

/// Verifica che il pool risponda.
pub async fn ping(pool: &Pool) -> bool {
    sqlx::query(&sql("SELECT 1")).execute(pool).await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::{rewrite_placeholders, split_sql_statements};

    #[test]
    fn sqlite_placeholders_untouched() {
        let q = "SELECT * FROM t WHERE a = ? AND b = '?'";
        assert_eq!(rewrite_placeholders(q, false), q);
    }

    #[test]
    fn postgres_placeholders_renumbered() {
        let q = "UPDATE t SET a = ? WHERE id = ? AND x = ?";
        assert_eq!(
            rewrite_placeholders(q, true),
            "UPDATE t SET a = $1 WHERE id = $2 AND x = $3"
        );
    }

    #[test]
    fn postgres_quoted_placeholders_preserved() {
        let q = "SELECT '?' AS q, 'it''s ?' AS e, \"a?\" FROM t WHERE x = ? AND y = ?";
        assert_eq!(
            rewrite_placeholders(q, true),
            "SELECT '?' AS q, 'it''s ?' AS e, \"a?\" FROM t WHERE x = $1 AND y = $2"
        );
    }

    #[test]
    fn split_statements_ignores_comments_and_blank_lines() {
        let sql = "-- commento\nCREATE TABLE a (id TEXT);\n\n-- altro\nCREATE INDEX i ON a(id);\nINSERT INTO a VALUES ('x');\n";
        let stmts = split_sql_statements(sql);
        assert_eq!(stmts.len(), 3);
        assert!(stmts[0].starts_with("CREATE TABLE a"));
        assert!(stmts[1].starts_with("CREATE INDEX"));
        assert!(stmts[2].starts_with("INSERT INTO a"));
        assert!(stmts.iter().all(|s| !s.trim_end().ends_with(';')));
    }

    #[test]
    fn split_multiline_statement() {
        let sql = "CREATE TABLE b (\n  id BIGINT NOT NULL,\n  name TEXT NOT NULL\n);\nUPDATE b SET name = 'x';";
        let stmts = split_sql_statements(sql);
        assert_eq!(stmts.len(), 2);
        assert!(stmts[0].contains("name TEXT NOT NULL"));
        assert_eq!(stmts[1], "UPDATE b SET name = 'x'");
    }
}
