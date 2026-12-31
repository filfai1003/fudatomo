use crate::error::ApiResult;
use crate::models::Card;
use sqlx::{Any, Executor};

pub async fn list_all<'e, E>(executor: E) -> ApiResult<Vec<Card>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<Card> = sqlx::query_as(&crate::db::sql("SELECT * FROM cards ORDER BY deck_id, sort_order, id"))
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

pub async fn find_by_id<'e, E>(executor: E, card_id: &str) -> ApiResult<Option<Card>>
where
    E: Executor<'e, Database = Any>,
{
    let card: Option<Card> = sqlx::query_as(&crate::db::sql("SELECT * FROM cards WHERE id = ?"))
        .bind(card_id)
        .fetch_optional(executor)
        .await?;
    Ok(card)
}

pub async fn count<'e, E>(executor: E) -> ApiResult<i64>
where
    E: Executor<'e, Database = Any>,
{
    let row: (i64,) = sqlx::query_as(&crate::db::sql("SELECT COUNT(*) FROM cards"))
        .fetch_one(executor)
        .await?;
    Ok(row.0)
}
