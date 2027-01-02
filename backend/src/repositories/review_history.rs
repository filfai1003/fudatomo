use crate::error::ApiResult;
use crate::models::ReviewHistory;
use sqlx::{Any, Executor};

pub async fn find_by_id<'e, E>(executor: E, id: &str) -> ApiResult<Option<ReviewHistory>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<ReviewHistory> = sqlx::query_as(&crate::db::sql("SELECT * FROM review_history WHERE id = ?"))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(row)
}

pub async fn find_by_id_and_user<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
) -> ApiResult<Option<ReviewHistory>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<ReviewHistory> =
        sqlx::query_as(&crate::db::sql("SELECT * FROM review_history WHERE id = ? AND user_id = ?"))
            .bind(id)
            .bind(user_id)
            .fetch_optional(executor)
            .await?;
    Ok(row)
}

pub async fn exists_id<'e, E>(executor: E, id: &str) -> ApiResult<bool>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> = sqlx::query_as(&crate::db::sql("SELECT id FROM review_history WHERE id = ?"))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(row.is_some())
}

pub async fn list_by_user_since<'e, E>(
    executor: E,
    user_id: &str,
    since: i64,
) -> ApiResult<Vec<ReviewHistory>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<ReviewHistory> = sqlx::query_as(
        &crate::db::sql("SELECT * FROM review_history WHERE user_id = ? AND reviewed_at >= ? ORDER BY reviewed_at"),
    )
    .bind(user_id)
    .bind(since)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<ReviewHistory>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<ReviewHistory> = sqlx::query_as(&crate::db::sql("SELECT * FROM review_history WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

/// Nuove carte già usate in un intervallo, raggruppate per `deck_id`.
pub async fn new_used_by_deck<'e, E>(
    executor: E,
    user_id: &str,
    start: i64,
    end: i64,
) -> ApiResult<Vec<(String, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<(String, i64)> = sqlx::query_as(
        &crate::db::sql("SELECT c.deck_id, COUNT(DISTINCT r.card_id) FROM review_history r \
         JOIN cards c ON c.id = r.card_id \
         JOIN card_progress p ON p.user_id = r.user_id AND p.card_id = r.card_id AND p.direction = r.direction \
         WHERE r.user_id = ? AND r.state_before = 'new' AND r.was_early = 0 AND r.free_mode = 0 \
           AND r.reviewed_at >= ? AND r.reviewed_at < ? AND p.origin = 'learned' \
         GROUP BY c.deck_id"),
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Giorni distinti (epoch / 86400000) con almeno una revisione dall'istante `since`.
pub async fn distinct_review_days<'e, E>(
    executor: E,
    user_id: &str,
    since: i64,
) -> ApiResult<Vec<i64>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<(i64,)> = sqlx::query_as(
        &crate::db::sql("SELECT DISTINCT reviewed_at / 86400000 FROM review_history WHERE user_id = ? AND reviewed_at >= ?"),
    )
    .bind(user_id)
    .bind(since)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

pub async fn insert<'e, E>(executor: E, h: &ReviewHistory) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO review_history (id, user_id, card_id, direction, session_id, rating, state_before, state_after, stability_after, difficulty_after, elapsed_ms, scheduled_days, reviewed_at, was_early, free_mode, device_id, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(&h.id)
    .bind(&h.user_id)
    .bind(&h.card_id)
    .bind(&h.direction)
    .bind(&h.session_id)
    .bind(h.rating)
    .bind(&h.state_before)
    .bind(&h.state_after)
    .bind(h.stability_after)
    .bind(h.difficulty_after)
    .bind(h.elapsed_ms)
    .bind(h.scheduled_days)
    .bind(h.reviewed_at)
    .bind(h.was_early)
    .bind(h.free_mode)
    .bind(&h.device_id)
    .bind(h.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete<'e, E>(executor: E, id: &str, user_id: &str) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("DELETE FROM review_history WHERE id = ? AND user_id = ?"))
        .bind(id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}
