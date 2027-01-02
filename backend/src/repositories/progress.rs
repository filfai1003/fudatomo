use crate::error::ApiResult;
use crate::models::CardProgress;
use sqlx::{Any, Executor};

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<CardProgress>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<CardProgress> = sqlx::query_as(&crate::db::sql("SELECT * FROM card_progress WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

pub async fn find_by_user_card_direction<'e, E>(
    executor: E,
    user_id: &str,
    card_id: &str,
    direction: &str,
) -> ApiResult<Option<CardProgress>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<CardProgress> = sqlx::query_as(
        &crate::db::sql("SELECT * FROM card_progress WHERE user_id = ? AND card_id = ? AND direction = ?"),
    )
    .bind(user_id)
    .bind(card_id)
    .bind(direction)
    .fetch_optional(executor)
    .await?;
    Ok(row)
}

pub async fn version_by_user_card_direction<'e, E>(
    executor: E,
    user_id: &str,
    card_id: &str,
    direction: &str,
) -> ApiResult<Option<i64>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(i64,)> = sqlx::query_as(
        &crate::db::sql("SELECT version FROM card_progress WHERE user_id = ? AND card_id = ? AND direction = ?"),
    )
    .bind(user_id)
    .bind(card_id)
    .bind(direction)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|r| r.0))
}

pub async fn insert<'e, E>(executor: E, p: &CardProgress) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO card_progress (id, user_id, card_id, direction, state, due_at, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, review_count, last_review_at, avg_response_ms, known_before, origin, version, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(&p.id)
    .bind(&p.user_id)
    .bind(&p.card_id)
    .bind(&p.direction)
    .bind(&p.state)
    .bind(p.due_at)
    .bind(p.stability)
    .bind(p.difficulty)
    .bind(p.elapsed_days)
    .bind(p.scheduled_days)
    .bind(p.reps)
    .bind(p.lapses)
    .bind(p.review_count)
    .bind(p.last_review_at)
    .bind(p.avg_response_ms)
    .bind(p.known_before)
    .bind(&p.origin)
    .bind(p.version)
    .bind(p.updated_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_after_review<'e, E>(executor: E, p: &CardProgress) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE card_progress SET state = ?, due_at = ?, stability = ?, difficulty = ?, elapsed_days = ?, scheduled_days = ?, reps = ?, lapses = ?, review_count = ?, last_review_at = ?, avg_response_ms = ?, known_before = ?, origin = ?, version = ?, updated_at = ? WHERE id = ? AND user_id = ?"),
    )
    .bind(&p.state)
    .bind(p.due_at)
    .bind(p.stability)
    .bind(p.difficulty)
    .bind(p.elapsed_days)
    .bind(p.scheduled_days)
    .bind(p.reps)
    .bind(p.lapses)
    .bind(p.review_count)
    .bind(p.last_review_at)
    .bind(p.avg_response_ms)
    .bind(p.known_before)
    .bind(&p.origin)
    .bind(p.version)
    .bind(p.updated_at)
    .bind(&p.id)
    .bind(&p.user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete<'e, E>(executor: E, id: &str, user_id: &str) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("DELETE FROM card_progress WHERE id = ? AND user_id = ?"))
        .bind(id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}
