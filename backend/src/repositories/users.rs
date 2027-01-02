use crate::error::ApiResult;
use crate::models::User;
use sqlx::{Any, Executor};

pub async fn find_by_id<'e, E>(executor: E, id: &str) -> ApiResult<Option<User>>
where
    E: Executor<'e, Database = Any>,
{
    let user: Option<User> = sqlx::query_as(&crate::db::sql("SELECT * FROM users WHERE id = ?"))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(user)
}

pub async fn find_by_email<'e, E>(executor: E, email: &str) -> ApiResult<Option<User>>
where
    E: Executor<'e, Database = Any>,
{
    let user: Option<User> = sqlx::query_as(&crate::db::sql("SELECT * FROM users WHERE email = ?"))
        .bind(email)
        .fetch_optional(executor)
        .await?;
    Ok(user)
}

pub async fn find_id_by_email<'e, E>(executor: E, email: &str) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> = sqlx::query_as(&crate::db::sql("SELECT id FROM users WHERE email = ?"))
        .bind(email)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    email: &Option<String>,
    display_name: &str,
    password_hash: &Option<String>,
    is_guest: bool,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO users (id, email, display_name, password_hash, is_guest, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(email)
    .bind(display_name)
    .bind(password_hash)
    .bind(if is_guest { 1i64 } else { 0i64 })
    .bind(now)
    .bind(now)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_display_name<'e, E>(executor: E, id: &str, display_name: &str) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("UPDATE users SET display_name = ? WHERE id = ?"))
        .bind(display_name)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_onboarding<'e, E>(
    executor: E,
    id: &str,
    onboarding_level: &str,
    mother_tongue: &str,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE users SET onboarding_level = ?, mother_tongue = ?, updated_at = ?, version = version + 1 WHERE id = ?"),
    )
    .bind(onboarding_level)
    .bind(mother_tongue)
    .bind(now)
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_mother_tongue<'e, E>(
    executor: E,
    id: &str,
    mother_tongue: &str,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("UPDATE users SET mother_tongue = ?, updated_at = ? WHERE id = ?"))
        .bind(mother_tongue)
        .bind(now)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn upgrade_guest<'e, E>(
    executor: E,
    id: &str,
    email: &str,
    display_name: &str,
    password_hash: &str,
    now: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql(
        "UPDATE users SET email = ?, display_name = ?, password_hash = ?, is_guest = 0, updated_at = ? WHERE id = ? AND is_guest = 1",
    ))
    .bind(email)
    .bind(display_name)
    .bind(password_hash)
    .bind(now)
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}
