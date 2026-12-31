use crate::error::ApiResult;
use crate::models::DailyPlan;
use sqlx::{Any, Executor};

pub async fn find_id<'e, E>(executor: E, user_id: &str, date: &str) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> =
        sqlx::query_as(&crate::db::sql("SELECT id FROM daily_plans WHERE user_id = ? AND date = ?"))
            .bind(user_id)
            .bind(date)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|r| r.0))
}

pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    date: &str,
    new_budget: &str,
    reviews_due: i64,
    capacity: f64,
    decisions: &str,
    created_at: i64,
    updated_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO daily_plans (id, user_id, date, new_budget, reviews_due, capacity, decisions, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(date)
    .bind(new_budget)
    .bind(reviews_due)
    .bind(capacity)
    .bind(decisions)
    .bind(created_at)
    .bind(updated_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update<'e, E>(
    executor: E,
    id: &str,
    new_budget: &str,
    reviews_due: i64,
    capacity: f64,
    decisions: &str,
    updated_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE daily_plans SET new_budget = ?, reviews_due = ?, capacity = ?, decisions = ?, updated_at = ? WHERE id = ?"),
    )
    .bind(new_budget)
    .bind(reviews_due)
    .bind(capacity)
    .bind(decisions)
    .bind(updated_at)
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<DailyPlan>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<DailyPlan> = sqlx::query_as(&crate::db::sql("SELECT * FROM daily_plans WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}
