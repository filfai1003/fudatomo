use crate::error::ApiResult;
use sqlx::{Any, Executor};

pub async fn get_json<'e, E>(executor: E, user_id: &str) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> =
        sqlx::query_as(&crate::db::sql("SELECT settings FROM user_settings WHERE user_id = ?"))
            .bind(user_id)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|r| r.0))
}

pub async fn get_version<'e, E>(executor: E, user_id: &str) -> ApiResult<Option<i64>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(i64,)> = sqlx::query_as(&crate::db::sql("SELECT version FROM user_settings WHERE user_id = ?"))
        .bind(user_id)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn get_json_version_updated<'e, E>(
    executor: E,
    user_id: &str,
) -> ApiResult<Option<(String, i64, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String, i64, i64)> = sqlx::query_as(
        &crate::db::sql("SELECT settings, version, updated_at FROM user_settings WHERE user_id = ?"),
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await?;
    Ok(row)
}

pub async fn insert<'e, E>(
    executor: E,
    user_id: &str,
    settings_json: &str,
    version: i64,
    updated_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("INSERT INTO user_settings (user_id, settings, version, updated_at) VALUES (?, ?, ?, ?)"))
        .bind(user_id)
        .bind(settings_json)
        .bind(version)
        .bind(updated_at)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update<'e, E>(
    executor: E,
    user_id: &str,
    settings_json: &str,
    version: i64,
    updated_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("UPDATE user_settings SET settings = ?, version = ?, updated_at = ? WHERE user_id = ?"))
        .bind(settings_json)
        .bind(version)
        .bind(updated_at)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn insert_default_preferences<'e, E>(executor: E, user_id: &str, now: i64) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("INSERT INTO session_preferences (user_id, preferences, version, updated_at) VALUES (?, '{}', 1, ?)"))
        .bind(user_id)
        .bind(now)
        .execute(executor)
        .await?;
    Ok(())
}
