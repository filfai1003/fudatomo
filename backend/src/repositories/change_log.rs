use crate::error::ApiResult;
use sqlx::{Any, Executor};

#[allow(clippy::too_many_arguments)]
pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    entity_type: &str,
    entity_id: &str,
    version: i64,
    operation: &str,
    changed_at: i64,
    device_id: &str,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO change_log (id, user_id, entity_type, entity_id, version, operation, changed_at, device_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(version)
    .bind(operation)
    .bind(changed_at)
    .bind(device_id)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::type_complexity)]
pub async fn list_since<'e, E>(
    executor: E,
    user_id: &str,
    since: i64,
    limit: i64,
) -> ApiResult<Vec<(String, String, String, i64, String, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<(String, String, String, i64, String, i64)> = sqlx::query_as(
        &crate::db::sql("SELECT id, entity_type, entity_id, version, operation, changed_at FROM change_log WHERE user_id = ? AND changed_at > ? ORDER BY changed_at ASC LIMIT ?"),
    )
    .bind(user_id)
    .bind(since)
    .bind(limit)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}
