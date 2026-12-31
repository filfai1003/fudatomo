use crate::error::ApiResult;
use crate::models::ScheduledBreak;
use sqlx::{Any, Executor};

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<ScheduledBreak>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<ScheduledBreak> =
        sqlx::query_as(&crate::db::sql("SELECT * FROM scheduled_breaks WHERE user_id = ? ORDER BY starts_on"))
            .bind(user_id)
            .fetch_all(executor)
            .await?;
    Ok(rows)
}

pub async fn list_active_on<'e, E>(
    executor: E,
    user_id: &str,
    date: &str,
) -> ApiResult<Vec<ScheduledBreak>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<ScheduledBreak> = sqlx::query_as(
        &crate::db::sql("SELECT * FROM scheduled_breaks WHERE user_id = ? AND starts_on <= ? AND ends_on >= ? ORDER BY starts_on"),
    )
    .bind(user_id)
    .bind(date)
    .bind(date)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

pub async fn insert<'e, E>(executor: E, b: &ScheduledBreak) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO scheduled_breaks (id, user_id, starts_on, ends_on, kind, note, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(&b.id)
    .bind(&b.user_id)
    .bind(&b.starts_on)
    .bind(&b.ends_on)
    .bind(&b.kind)
    .bind(&b.note)
    .bind(b.created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete<'e, E>(executor: E, id: &str, user_id: &str) -> ApiResult<u64>
where
    E: Executor<'e, Database = Any>,
{
    let res = sqlx::query(&crate::db::sql("DELETE FROM scheduled_breaks WHERE id = ? AND user_id = ?"))
        .bind(id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(res.rows_affected())
}

pub async fn exists<'e, E>(executor: E, id: &str) -> ApiResult<bool>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> = sqlx::query_as(&crate::db::sql("SELECT id FROM scheduled_breaks WHERE id = ?"))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(row.is_some())
}
