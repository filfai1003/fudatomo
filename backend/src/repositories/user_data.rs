//! Repository per l'eliminazione di tutti i dati personali di un utente.
//!
//! Unico punto con SQL: cancellazione transazionale delle tabelle personali,
//! reset delle impostazioni ai valori predefiniti e reset dell'onboarding per
//! gli account registrati; eliminazione completa (cascade) per gli account
//! ospite.

use crate::db::Pool;
use crate::error::ApiResult;

/// Tabelle personali con `user_id` da azzerare (ordine compatibile con le FK).
const PERSONAL_TABLES: &[&str] = &[
    "review_history",
    "card_progress",
    "study_sessions",
    "daily_plans",
    "adaptive_metrics",
    "scheduled_breaks",
    "writing_attempts",
    "placement_results",
    "sync_operations",
    "sync_conflicts",
    "change_log",
    "session_preferences",
];

/// Elimina tutti i dati personali dell'utente registrato in un'unica
/// transazione: contenuti personali, dispositivi, impostazioni riportate ai
/// default e onboarding da rifare. L'account (email/password) e le sessioni di
/// autenticazione restano, così l'utente può continuare a usare l'app.
pub async fn wipe_registered_user(
    pool: &Pool,
    user_id: &str,
    default_settings_json: &str,
    now: i64,
) -> ApiResult<()> {
    let mut tx = pool.begin().await?;

    for table in PERSONAL_TABLES {
        // I nomi delle tabelle sono costanti interne, non input utente.
        let sql = format!("DELETE FROM {table} WHERE user_id = ?");
        sqlx::query(&crate::db::sql(&sql)).bind(user_id).execute(&mut *tx).await?;
    }
    sqlx::query(&crate::db::sql("DELETE FROM devices WHERE user_id = ?"))
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    // Impostazioni riportate ai valori predefiniti (o ricreate se assenti).
    let existing = sqlx::query_as::<_, (String,)>(&crate::db::sql("SELECT user_id FROM user_settings WHERE user_id = ?"))
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
    if existing.is_some() {
        sqlx::query(&crate::db::sql("UPDATE user_settings SET settings = ?, version = version + 1, updated_at = ? WHERE user_id = ?"))
            .bind(default_settings_json)
            .bind(now)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query(&crate::db::sql("INSERT INTO user_settings (user_id, settings, version, updated_at) VALUES (?, ?, 1, ?)"))
            .bind(user_id)
            .bind(default_settings_json)
            .bind(now)
            .execute(&mut *tx)
            .await?;
    }

    // Onboarding da rifare, lingua madre predefinita.
    sqlx::query(&crate::db::sql(
        "UPDATE users SET onboarding_level = 'absolute_beginner', mother_tongue = 'it', updated_at = ?, version = version + 1 WHERE id = ?",
    ))
    .bind(now)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

/// Elimina completamente un account ospite: le FK `ON DELETE CASCADE` rimuovono
/// anche progressi, storico, sessioni, impostazioni, dispositivi e sessioni di
/// autenticazione.
pub async fn delete_guest_user(pool: &Pool, user_id: &str) -> ApiResult<bool> {
    let res = sqlx::query(&crate::db::sql("DELETE FROM users WHERE id = ? AND is_guest = 1"))
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
