//! Pause programmate e giornate speciali (leggera, intensiva, recupero).

use crate::db::{now_ms, Pool};
use crate::dto::breaks::{BreakRequest, BreakResponse};
use crate::error::{ApiError, ApiResult};
use crate::models::ScheduledBreak;
use crate::repositories::breaks;

pub async fn list_breaks(pool: &Pool, user_id: &str) -> ApiResult<Vec<ScheduledBreak>> {
    breaks::list_by_user(pool, user_id).await
}

pub async fn create_break(pool: &Pool, user_id: &str, req: &BreakRequest) -> ApiResult<BreakResponse> {
    let ends = req.ends_on.clone().unwrap_or_else(|| req.starts_on.clone());
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_ms();
    let stored = ScheduledBreak {
        id: id.clone(),
        user_id: user_id.to_string(),
        starts_on: req.starts_on.clone(),
        ends_on: ends.clone(),
        kind: req.kind.clone(),
        note: req.note.chars().take(200).collect::<String>(),
        created_at: now,
    };
    breaks::insert(pool, &stored).await?;
    Ok(BreakResponse {
        id,
        starts_on: req.starts_on.clone(),
        ends_on: ends,
        kind: req.kind.clone(),
        note: req.note.clone(),
        created_at: now,
    })
}

pub async fn delete_break(pool: &Pool, user_id: &str, id: &str) -> ApiResult<()> {
    if breaks::delete(pool, id, user_id).await? == 0 {
        return Err(ApiError::not_found("Giornata speciale non trovata"));
    }
    Ok(())
}
