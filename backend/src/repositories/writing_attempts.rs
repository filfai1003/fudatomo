use crate::error::ApiResult;
use crate::models::WritingAttempt;
use sqlx::{Any, Executor};

pub async fn insert<'e, E>(executor: E, a: &WritingAttempt) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO writing_attempts (id, user_id, card_id, direction, input, expected, is_correct, error_types, diff, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(&a.id)
    .bind(&a.user_id)
    .bind(&a.card_id)
    .bind(&a.direction)
    .bind(&a.input)
    .bind(&a.expected)
    .bind(a.is_correct)
    .bind(&a.error_types)
    .bind(&a.diff)
    .bind(a.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn exists<'e, E>(executor: E, id: &str) -> ApiResult<bool>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> = sqlx::query_as(&crate::db::sql("SELECT id FROM writing_attempts WHERE id = ?"))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(row.is_some())
}

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<WritingAttempt>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<WritingAttempt> = sqlx::query_as(&crate::db::sql("SELECT * FROM writing_attempts WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

pub async fn delete<'e, E>(executor: E, id: &str, user_id: &str) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("DELETE FROM writing_attempts WHERE id = ? AND user_id = ?"))
        .bind(id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}
