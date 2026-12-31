use crate::error::ApiResult;
use sqlx::{Any, Executor};

/// Righe complete per il payload di bootstrap.
#[allow(clippy::type_complexity)]
pub async fn combinations_full<'e, E>(
    executor: E,
) -> ApiResult<Vec<(String, String, String, String, String, String, Option<String>, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows = sqlx::query_as(
        &crate::db::sql("SELECT id, script, base_component_id, small_component_id, result, romaji, card_id, sort_order FROM kana_combinations ORDER BY script, sort_order"),
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Componenti per il payload di bootstrap.
#[allow(clippy::type_complexity)]
pub async fn components_bootstrap<'e, E>(
    executor: E,
) -> ApiResult<Vec<(String, String, String, String, String, Option<String>, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows = sqlx::query_as(
        &crate::db::sql("SELECT id, script, char, romaji, kind, card_id, unlocked_by_default FROM kana_components ORDER BY script, sort_order"),
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Componenti con stato di sblocco (id, char, script, unlocked_by_default).
pub async fn components_unlock<'e, E>(
    executor: E,
) -> ApiResult<Vec<(String, String, String, i64)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows = sqlx::query_as(&crate::db::sql("SELECT id, char, script, unlocked_by_default FROM kana_components"))
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

/// Combinazioni con componenti (id, base_component_id, small_component_id, script).
pub async fn combinations_with_components<'e, E>(
    executor: E,
) -> ApiResult<Vec<(String, String, String, String)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows = sqlx::query_as(
        &crate::db::sql("SELECT id, base_component_id, small_component_id, script FROM kana_combinations"),
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Combinazioni per la costruzione delle sessioni (id, base, small, result).
pub async fn combinations_for_session<'e, E>(
    executor: E,
) -> ApiResult<Vec<(String, String, String, String)>>
where
    E: Executor<'e, Database = Any>,
{
    let rows = sqlx::query_as(
        &crate::db::sql("SELECT id, base_component_id, small_component_id, result FROM kana_combinations"),
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}
