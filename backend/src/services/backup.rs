//! Backup e ripristino dei dati personali dell'utente corrente.

use crate::db::{now_ms, Pool};
use crate::dto::backup::{BackupResponse, BackupUser, RestoreResponse};
use crate::error::{ApiError, ApiResult};
use crate::models::{CardProgress, ReviewHistory, UserSettings};
use crate::repositories::{
    breaks, metrics, plans, progress, review_history, sessions, users, writing_attempts,
};
use crate::services::settings::{get_settings, save_settings};
use serde_json::json;

pub async fn export_backup(pool: &Pool, user_id: &str) -> ApiResult<BackupResponse> {
    let user = users::find_by_id(pool, user_id).await?;
    let settings = get_settings(pool, user_id).await?;
    let progress = progress::list_by_user(pool, user_id).await?;
    let history = review_history::list_by_user(pool, user_id).await?;
    let study_sessions = sessions::list_by_user(pool, user_id).await?;
    let daily_plans = plans::list_by_user(pool, user_id).await?;
    let adaptive_metrics = metrics::list_by_user(pool, user_id).await?;
    let scheduled_breaks = breaks::list_by_user(pool, user_id).await?;
    let attempts = writing_attempts::list_by_user(pool, user_id).await?;
    Ok(BackupResponse {
        format: "fudatomo-backup".to_string(),
        format_version: 1,
        exported_at: now_ms(),
        user: user.map(|u| BackupUser {
            id: u.id,
            email: u.email,
            display_name: u.display_name,
            onboarding_level: u.onboarding_level,
            mother_tongue: u.mother_tongue,
        }),
        settings,
        progress,
        review_history: history,
        study_sessions,
        daily_plans,
        adaptive_metrics,
        scheduled_breaks,
        writing_attempts: attempts,
    })
}

/// Ripristina un backup nei dati personali dell'utente corrente.
/// Le revisioni vengono reinserite in modo idempotente (nessun duplicato).
pub async fn import_backup(
    pool: &Pool,
    user_id: &str,
    backup: &serde_json::Value,
) -> ApiResult<RestoreResponse> {
    if backup.get("format").and_then(|v| v.as_str()) != Some("fudatomo-backup") {
        return Err(ApiError::bad_request("Formato del backup non riconosciuto"));
    }
    let history: Vec<ReviewHistory> = serde_json::from_value(
        backup
            .get("review_history")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
    .map_err(|e| ApiError::bad_request(format!("review_history non valido: {e}")))?;
    let progress_rows: Vec<CardProgress> = serde_json::from_value(
        backup
            .get("progress")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
    .map_err(|e| ApiError::bad_request(format!("progress non valido: {e}")))?;
    let settings: UserSettings = serde_json::from_value(
        backup
            .get("settings")
            .cloned()
            .unwrap_or_else(|| json!({})),
    )
    .unwrap_or_default();

    let mut tx = pool.begin().await?;
    // Progressi: upsert per (user, card, direction), mantenendo i più recenti.
    for p in &progress_rows {
        if p.user_id != user_id {
            continue;
        }
        let existing =
            progress::version_by_user_card_direction(&mut *tx, user_id, &p.card_id, &p.direction)
                .await?;
        if existing.is_none() {
            let mut row = p.clone();
            if row.id.is_empty() {
                row.id = uuid::Uuid::new_v4().to_string();
            }
            row.user_id = user_id.to_string();
            progress::insert(&mut *tx, &row).await?;
        }
    }
    let mut imported = 0usize;
    for h in &history {
        if h.user_id != user_id {
            continue;
        }
        if review_history::exists_id(&mut *tx, &h.id).await? {
            continue;
        }
        let mut row = h.clone();
        row.user_id = user_id.to_string();
        review_history::insert(&mut *tx, &row).await?;
        imported += 1;
    }
    tx.commit().await?;
    save_settings(pool, user_id, &settings).await?;
    Ok(RestoreResponse {
        restored: true,
        progress_seen: progress_rows.len(),
        reviews_imported: imported,
    })
}
