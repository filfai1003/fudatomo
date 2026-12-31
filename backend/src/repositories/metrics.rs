use crate::error::ApiResult;
use crate::models::AdaptiveMetric;
use sqlx::{Any, Executor};

pub async fn find_id<'e, E>(executor: E, user_id: &str, date: &str) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> =
        sqlx::query_as(&crate::db::sql("SELECT id FROM adaptive_metrics WHERE user_id = ? AND date = ?"))
            .bind(user_id)
            .bind(date)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|r| r.0))
}

#[allow(clippy::too_many_arguments)]
pub async fn update<'e, E>(
    executor: E,
    id: &str,
    capacity: f64,
    accuracy: f64,
    avg_response_ms: i64,
    retention: f64,
    workload: f64,
    consistency: f64,
    metrics: &str,
    computed_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE adaptive_metrics SET capacity = ?, accuracy = ?, avg_response_ms = ?, retention = ?, workload = ?, consistency = ?, metrics = ?, computed_at = ? WHERE id = ?"),
    )
    .bind(capacity)
    .bind(accuracy)
    .bind(avg_response_ms)
    .bind(retention)
    .bind(workload)
    .bind(consistency)
    .bind(metrics)
    .bind(computed_at)
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    date: &str,
    capacity: f64,
    accuracy: f64,
    avg_response_ms: i64,
    retention: f64,
    workload: f64,
    consistency: f64,
    metrics: &str,
    computed_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO adaptive_metrics (id, user_id, date, capacity, accuracy, avg_response_ms, retention, workload, consistency, metrics, computed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(date)
    .bind(capacity)
    .bind(accuracy)
    .bind(avg_response_ms)
    .bind(retention)
    .bind(workload)
    .bind(consistency)
    .bind(metrics)
    .bind(computed_at)
    .execute(executor)
    .await?;
    Ok(())
}

/// Ultime `limit` capacità giornaliere, dalla più vecchia alla più recente.
pub async fn recent_capacities<'e, E>(
    executor: E,
    user_id: &str,
    limit: i64,
) -> ApiResult<Vec<f64>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<(f64,)> = sqlx::query_as(
        &crate::db::sql("SELECT capacity FROM adaptive_metrics WHERE user_id = ? ORDER BY date DESC LIMIT ?"),
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(executor)
    .await?;
    let mut out: Vec<f64> = rows.into_iter().map(|r| r.0).collect();
    out.reverse();
    Ok(out)
}

pub async fn list_since<'e, E>(
    executor: E,
    user_id: &str,
    since: &str,
) -> ApiResult<Vec<AdaptiveMetric>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<AdaptiveMetric> = sqlx::query_as(
        &crate::db::sql("SELECT * FROM adaptive_metrics WHERE user_id = ? AND date >= ? ORDER BY date"),
    )
    .bind(user_id)
    .bind(since)
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<AdaptiveMetric>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<AdaptiveMetric> = sqlx::query_as(&crate::db::sql("SELECT * FROM adaptive_metrics WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}
