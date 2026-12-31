//! Inserimenti dei contenuti didattici condivisi (usati dal seeding).
//! Tutto l'SQL del seeding vive qui; il servizio coordina la transazione.

use crate::error::ApiResult;
use sqlx::{Any, Executor};

#[allow(clippy::too_many_arguments)]
pub async fn insert_kana_card<'e, E>(
    executor: E,
    card_id: &str,
    deck_id: &str,
    front: &str,
    back: &str,
    reading: &str,
    extra: &str,
    category: &str,
    sort_order: i64,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO cards (id, deck_id, kind, front, back, reading, extra, difficulty, tags, sort_order, version, created_at) VALUES (?, ?, 'kana', ?, ?, ?, ?, 1, ?, ?, 1, ?)"),
    )
    .bind(card_id)
    .bind(deck_id)
    .bind(front)
    .bind(back)
    .bind(reading)
    .bind(extra)
    .bind(category)
    .bind(sort_order)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_component<'e, E>(
    executor: E,
    id: &str,
    script: &str,
    char: &str,
    romaji: &str,
    kind: &str,
    base_char: &str,
    row: &str,
    card_id: &Option<String>,
    unlocked_by_default: i64,
    sort_order: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO kana_components (id, script, char, romaji, kind, base_char, row, card_id, unlocked_by_default, sort_order) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(script)
    .bind(char)
    .bind(romaji)
    .bind(kind)
    .bind(base_char)
    .bind(row)
    .bind(card_id)
    .bind(unlocked_by_default)
    .bind(sort_order)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_kana_combination_card<'e, E>(
    executor: E,
    card_id: &str,
    deck_id: &str,
    front: &str,
    back: &str,
    reading: &str,
    extra: &str,
    difficulty: i64,
    tags: &str,
    sort_order: i64,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO cards (id, deck_id, kind, front, back, reading, extra, difficulty, tags, sort_order, version, created_at) VALUES (?, ?, 'kana_combination', ?, ?, ?, ?, ?, ?, ?, 1, ?)"),
    )
    .bind(card_id)
    .bind(deck_id)
    .bind(front)
    .bind(back)
    .bind(reading)
    .bind(extra)
    .bind(difficulty)
    .bind(tags)
    .bind(sort_order)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_kana_combination<'e, E>(
    executor: E,
    id: &str,
    script: &str,
    base_component_id: &str,
    small_component_id: &str,
    result: &str,
    romaji: &str,
    kind: &str,
    card_id: &str,
    sort_order: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO kana_combinations (id, script, base_component_id, small_component_id, result, romaji, kind, card_id, sort_order) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"),
    )
    .bind(id)
    .bind(script)
    .bind(base_component_id)
    .bind(small_component_id)
    .bind(result)
    .bind(romaji)
    .bind(kind)
    .bind(card_id)
    .bind(sort_order)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_component_card_id<'e, E>(
    executor: E,
    card_id: &str,
    component_id: &str,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("UPDATE kana_components SET card_id = ? WHERE id = ?"))
        .bind(card_id)
        .bind(component_id)
        .execute(executor)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_vocab_card<'e, E>(
    executor: E,
    card_id: &str,
    front: &str,
    back: &str,
    reading: &str,
    extra: &str,
    difficulty: i64,
    pos: &str,
    sort_order: i64,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO cards (id, deck_id, kind, front, back, reading, extra, difficulty, tags, sort_order, version, created_at) VALUES (?, 'deck-vocabolario', 'vocab', ?, ?, ?, ?, ?, ?, ?, 1, ?)"),
    )
    .bind(card_id)
    .bind(front)
    .bind(back)
    .bind(reading)
    .bind(extra)
    .bind(difficulty)
    .bind(pos)
    .bind(sort_order)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn insert_vocabulary_direction<'e, E>(
    executor: E,
    card_id: &str,
    direction: &str,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(&crate::db::sql("INSERT INTO vocabulary_directions (card_id, direction) VALUES (?, ?)"))
        .bind(card_id)
        .bind(direction)
        .execute(executor)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_grammar_card<'e, E>(
    executor: E,
    card_id: &str,
    front: &str,
    back: &str,
    extra: &str,
    difficulty: i64,
    level: &str,
    sort_order: i64,
    created_at: i64,
) -> ApiResult<()>
where
    E: Executor<'e, Database = Any>,
{
    sqlx::query(
        &crate::db::sql("INSERT INTO cards (id, deck_id, kind, front, back, reading, extra, difficulty, tags, sort_order, version, created_at) VALUES (?, 'deck-grammatica', 'grammar', ?, ?, '', ?, ?, ?, ?, 1, ?)"),
    )
    .bind(card_id)
    .bind(front)
    .bind(back)
    .bind(extra)
    .bind(difficulty)
    .bind(level)
    .bind(sort_order)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}
