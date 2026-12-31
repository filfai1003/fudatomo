use crate::error::ApiResult;
use sqlx::{Any, Executor};

#[allow(clippy::too_many_arguments)]
pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    entity_type: &str,
    entity_id: &str,
    local_version: i64,
    remote_version: i64,
    resolution: &str,
    details: &str,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO sync_conflicts (id, user_id, entity_type, entity_id, local_version, remote_version, resolution, details, created_at, resolved_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(local_version)
    .bind(remote_version)
    .bind(resolution)
    .bind(details)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::type_complexity)]
pub async fn list_by_user<'e, E>(
    executor: E,
    user_id: &str,
) -> ApiResult<Vec<(String, String, String, i64, i64, String, String, i64, Option<i64>)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<(String, String, String, i64, i64, String, String, i64, Option<i64>)> = sqlx::query_as(
        &crate::db::sql("SELECT id, entity_type, entity_id, local_version, remote_version, resolution, details, created_at, resolved_at FROM sync_conflicts WHERE user_id = ? ORDER BY created_at DESC LIMIT 100"),
    )
    .bind(user_id)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

pub async fn resolve<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    resolution: &str,
    resolved_at: i64,
) -> ApiResult<u64>
where
    E: Executor<'e, Database = Any>,
{
    let res = sqlx::query(
        &crate::db::sql("UPDATE sync_conflicts SET resolution = ?, resolved_at = ? WHERE id = ? AND user_id = ?"),
    )
    .bind(resolution)
    .bind(resolved_at)
    .bind(id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(res.rows_affected())
}
