use crate::error::ApiResult;
use crate::models::StudySession;
use sqlx::{Any, Executor};

pub async fn find_active<'e, E>(executor: E, user_id: &str) -> ApiResult<Option<StudySession>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<StudySession> = sqlx::query_as(
        &crate::db::sql("SELECT * FROM study_sessions WHERE user_id = ? AND status IN ('active','paused') ORDER BY updated_at DESC LIMIT 1"),
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await?;
    Ok(row)
}

pub async fn find_by_id<'e, E>(
    executor: E,
    user_id: &str,
    id: &str,
) -> ApiResult<Option<StudySession>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<StudySession> =
        sqlx::query_as(&crate::db::sql("SELECT * FROM study_sessions WHERE id = ? AND user_id = ?"))
            .bind(id)
            .bind(user_id)
            .fetch_optional(executor)
            .await?;
    Ok(row)
}

pub async fn find_version_status<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
) -> ApiResult<Option<(i64, String)>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(i64, String)> =
        sqlx::query_as(&crate::db::sql("SELECT version, status FROM study_sessions WHERE id = ? AND user_id = ?"))
            .bind(id)
            .bind(user_id)
            .fetch_optional(executor)
            .await?;
    Ok(row)
}

pub async fn list_by_user<'e, E>(executor: E, user_id: &str) -> ApiResult<Vec<StudySession>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<StudySession> = sqlx::query_as(&crate::db::sql("SELECT * FROM study_sessions WHERE user_id = ?"))
        .bind(user_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

pub async fn insert<'e, E>(executor: E, s: &StudySession) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO study_sessions (id, user_id, kind, deck_ids, status, plan, state, started_at, ended_at, updated_at, version, device_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(&s.id)
    .bind(&s.user_id)
    .bind(&s.kind)
    .bind(&s.deck_ids)
    .bind(&s.status)
    .bind(&s.plan)
    .bind(&s.state)
    .bind(s.started_at)
    .bind(s.ended_at)
    .bind(s.updated_at)
    .bind(s.version)
    .bind(&s.device_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_state<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    status: &str,
    state: &str,
    updated_at: i64,
    ended_at: Option<i64>,
    version: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE study_sessions SET status = ?, state = ?, updated_at = ?, ended_at = ?, version = ? WHERE id = ? AND user_id = ?"),
    )
    .bind(status)
    .bind(state)
    .bind(updated_at)
    .bind(ended_at)
    .bind(version)
    .bind(id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_status<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    status: &str,
    updated_at: i64,
    ended_at: Option<i64>,
    version: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE study_sessions SET status = ?, updated_at = ?, ended_at = ?, version = ? WHERE id = ? AND user_id = ?"),
    )
    .bind(status)
    .bind(updated_at)
    .bind(ended_at)
    .bind(version)
    .bind(id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

/// Aggiorna una sessione esistente durante `session.upsert` di sync.
#[allow(clippy::too_many_arguments)]
pub async fn upsert_update<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    kind: &str,
    deck_ids: &str,
    status: &str,
    plan: &str,
    state: &str,
    ended_at: Option<i64>,
    updated_at: i64,
    version: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("UPDATE study_sessions SET kind = ?, deck_ids = ?, status = ?, plan = ?, state = ?, ended_at = ?, updated_at = ?, version = ? WHERE id = ? AND user_id = ?"),
    )
    .bind(kind)
    .bind(deck_ids)
    .bind(status)
    .bind(plan)
    .bind(state)
    .bind(ended_at)
    .bind(updated_at)
    .bind(version)
    .bind(id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}
