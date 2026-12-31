use crate::error::ApiResult;
use crate::models::Deck;
use sqlx::{Any, Executor};

pub async fn list<'e, E>(executor: E) -> ApiResult<Vec<Deck>>
where
    E: Executor<'e, Database = Any>,
{
    let rows: Vec<Deck> = sqlx::query_as(&crate::db::sql("SELECT * FROM decks ORDER BY sort_order"))
        .fetch_all(executor)
        .await?;
    Ok(rows)
}

pub async fn count<'e, E>(executor: E) -> ApiResult<i64>
where
    E: Executor<'e, Database = Any>,
{
    let row: (i64,) = sqlx::query_as(&crate::db::sql("SELECT COUNT(*) FROM decks"))
        .fetch_one(executor)
        .await?;
    Ok(row.0)
}

pub async fn insert<'e, E>(
    executor: E,
    id: &str,
    slug: &str,
    name: &str,
    description: &str,
    kind: &str,
    sort_order: i64,
    unlock_rule: &str,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO decks (id, slug, name, description, kind, sort_order, unlock_rule) VALUES (?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(slug)
    .bind(name)
    .bind(description)
    .bind(kind)
    .bind(sort_order)
    .bind(unlock_rule)
    .execute(executor)
    .await?;
    Ok(())
}
