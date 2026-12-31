use crate::error::ApiResult;
use sqlx::{Any, Executor};

pub async fn find_result<'e, E>(
    executor: E,
    id: &str,
) -> ApiResult<Option<(String, String, String)>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String, String, String)> = sqlx::query_as(
        &crate::db::sql("SELECT result, entity_type, entity_id FROM sync_operations WHERE id = ?"),
    )
    .bind(id)
    .fetch_optional(executor)
    .await?;
    Ok(row)
}

pub async fn find_result_only<'e, E>(executor: E, id: &str) -> ApiResult<Option<String>>
where
    E: Executor<'e, Database = Any>,
{
    let row: Option<(String,)> =
        sqlx::query_as(&crate::db::sql("SELECT result FROM sync_operations WHERE id = ?"))
            .bind(id)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|r| r.0))
}

/// Inserisce l'esito di un'operazione. Restituisce l'errore sqlx grezzo perché il
/// servizio distingue la violazione di chiave (elaborazione concorrente) e rilegge l'esito.
#[allow(clippy::too_many_arguments)]
pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    user_id: &str,
    device_id: &str,
    entity_type: &str,
    entity_id: &str,
    op_type: &str,
    payload: &str,
    client_timestamp: i64,
    server_timestamp: i64,
    result: &str,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO sync_operations (id, user_id, device_id, entity_type, entity_id, op_type, payload, client_timestamp, server_timestamp, result) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(user_id)
    .bind(device_id)
    .bind(entity_type)
    .bind(entity_id)
    .bind(op_type)
    .bind(payload)
    .bind(client_timestamp)
    .bind(server_timestamp)
    .bind(result)
    .execute(executor)
    .await?;
    Ok(())
}
