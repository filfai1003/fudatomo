use crate::error::ApiResult;
use sqlx::{Any, Executor};

pub async fn exists<'e, E>(executor: E, device_id: &str) -> ApiResult<bool>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> = sqlx::query_as(&crate::db::sql("SELECT id FROM devices WHERE id = ?"))
        .bind(device_id)
        .fetch_optional(executor)
        .await?;
    Ok(row.is_some())
}

pub async fn update_last_seen<'e, E>(
    executor: E,
    device_id: &str,
    user_id: &str,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("UPDATE devices SET last_seen_at = ? WHERE id = ? AND user_id = ?"))
        .bind(now)
        .bind(device_id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn insert<'e, E>(
    executor: E,
    device_id: &str,
    user_id: &str,
    name: &str,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("INSERT INTO devices (id, user_id, name, created_at, last_seen_at) VALUES (?, ?, ?, ?, ?)"))
        .bind(device_id)
        .bind(user_id)
        .bind(name)
        .bind(now)
        .bind(now)
        .execute(executor)
        .await?;
    Ok(())
}
