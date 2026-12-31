use crate::error::ApiResult;
use sqlx::{Any, Executor};

pub async fn insert<'e, E>(
    executor: E,
    token_hash: &str,
    user_id: &str,
    created_at: i64,
    expires_at: i64,
    device_id: Option<&str>,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO auth_sessions (token_hash, user_id, created_at, expires_at, device_id) VALUES (?, ?, ?, ?, ?)"),
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(created_at)
    .bind(expires_at)
    .bind(device_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_by_token_hash<'e, E>(executor: E, token_hash: &str) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("DELETE FROM auth_sessions WHERE token_hash = ?"))
        .bind(token_hash)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn user_id_by_token_hash<'e, E>(
    executor: E,
    token_hash: &str,
    now: i64,
) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> =
        sqlx::query_as(&crate::db::sql("SELECT user_id FROM auth_sessions WHERE token_hash = ? AND expires_at > ?"))
            .bind(token_hash)
            .bind(now)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|r| r.0))
}
