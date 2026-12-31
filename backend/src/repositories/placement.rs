use crate::error::ApiResult;
use sqlx::{Any, Executor};

pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    card_id: &str,
    direction: &str,
    correct: bool,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO placement_results (id, user_id, card_id, direction, correct, created_at) VALUES (?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(card_id)
    .bind(direction)
    .bind(if correct { 1i64 } else { 0i64 })
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}
