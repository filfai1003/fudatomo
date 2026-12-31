//! Seeding dei contenuti didattici condivisi (mazzi, carte, kana, combinazioni,
//! vocabolario, grammatica). Operazione idempotente: se i mazzi esistono già non
//! reinserisce nulla (nessun dato fittizio: i contenuti vengono dal dataset reale).
//!
//! L'SQL di inserimento è nei repository (`repositories::decks` e
//! `repositories::content`); questo servizio possiede solo la logica e la
//! transazione.

use crate::services::content::{deck_defs, parse_grammar_tsv, parse_vocab_tsv, GRAMMAR_TSV, VOCAB_TSV};
use crate::db::{now_ms, Pool};
use crate::engines::kana::{combination_defs, component_defs, HIRAGANA_BASE, KATAKANA_BASE};
use crate::error::{ApiError, ApiResult};
use crate::repositories::{cards, content, decks};
use serde_json::json;

#[derive(Debug, Clone, serde::Serialize)]
pub struct SeedReport {
    pub seeded: bool,
    pub decks: usize,
    pub cards: usize,
    pub vocab: usize,
    pub grammar: usize,
    pub components: usize,
    pub combinations: usize,
}

pub fn kana_card_id(script: &str, char: &str) -> String {
    format!("{script}-{char}")
}

pub fn component_id(script: &str, char: &str) -> String {
    format!("comp-{script}-{char}")
}

/// Popola i contenuti condivisi se il database è vuoto.
pub async fn seed_content(pool: &Pool) -> ApiResult<SeedReport> {
    let existing_decks = decks::count(pool).await?;
    if existing_decks > 0 {
        let cards_count = cards::count(pool).await?;
        return Ok(SeedReport {
            seeded: false,
            decks: existing_decks as usize,
            cards: cards_count as usize,
            vocab: 0,
            grammar: 0,
            components: 0,
            combinations: 0,
        });
    }

    let vocab = parse_vocab_tsv(VOCAB_TSV).map_err(ApiError::internal)?;
    let grammar = parse_grammar_tsv(GRAMMAR_TSV).map_err(ApiError::internal)?;

    let mut tx = pool.begin().await?;
    let now = now_ms();
    let mut cards_count = 0usize;

    // 1. Mazzi
    let seed_decks = deck_defs();
    for d in &seed_decks {
        decks::insert(
            &mut *tx,
            &d.id,
            &d.slug,
            &d.name,
            &d.description,
            &d.kind,
            d.sort_order,
            &d.unlock_rule.to_string(),
        )
        .await?;
    }

    // 2. Carte kana di base e kana piccoli
    let comps = component_defs();
    for c in comps
        .iter()
        .filter(|c| c.is_card && (c.kind == "base" || c.kind == "small" || c.kind == "sokuon"))
    {
        let card_id = kana_card_id(&c.script, &c.char);
        let deck_id = format!("deck-{}", c.script);
        let category = if c.kind == "base" {
            "base"
        } else {
            c.kind.as_str()
        };
        let extra = json!({
            "category": category,
            "script": c.script,
            "row": c.row,
            "component_id": component_id(&c.script, &c.char),
        });
        let sort_order = if c.kind == "base" {
            c.sort_order
        } else {
            100 + c.sort_order % 100
        };
        content::insert_kana_card(
            &mut *tx,
            &card_id,
            &deck_id,
            &c.char,
            &c.romaji,
            &c.romaji,
            &extra.to_string(),
            category,
            sort_order,
            now,
        )
        .await?;
        cards_count += 1;
    }

    // 3. Componenti kana
    let mut components_count = 0usize;
    for c in &comps {
        // I componenti derivati (が, ヴ...) ricevono la carta della combinazione
        // creata più avanti: qui card_id resta NULL e viene aggiornato dopo.
        let card_id: Option<String> = if c.is_card {
            Some(kana_card_id(&c.script, &c.char))
        } else {
            None
        };
        content::insert_component(
            &mut *tx,
            &component_id(&c.script, &c.char),
            &c.script,
            &c.char,
            &c.romaji,
            &c.kind,
            &c.base_char,
            &c.row,
            &card_id,
            if c.unlocked_by_default { 1i64 } else { 0i64 },
            c.sort_order,
        )
        .await?;
        components_count += 1;
    }

    // 4. Combinazioni kana dinamiche (carte + tabella kana_combinations)
    let combos = combination_defs();
    for combo in &combos {
        let card_id = kana_card_id(&combo.script, &combo.result);
        let deck_id = format!("deck-{}", combo.script);
        let base_card_id = kana_card_id(&combo.script, &combo.base_char);
        let small_card_id = if combo.small_char == crate::engines::kana::DAKUTEN
            || combo.small_char == crate::engines::kana::HANDAKUTEN
        {
            None
        } else if combo.kind == "foreign" {
            None
        } else {
            Some(kana_card_id(&combo.script, &combo.small_char))
        };
        let extra = json!({
            "category": combo.kind,
            "script": combo.script,
            "base_char": combo.base_char,
            "small_char": combo.small_char,
            "base_card_id": base_card_id,
            "small_card_id": small_card_id,
            "base_component_id": component_id(&combo.script, &combo.base_char),
            "small_component_id": component_id(&combo.script, &combo.small_char),
        });
        let difficulty = match combo.kind.as_str() {
            "dakuten" | "handakuten" => 2,
            "yoon" => 3,
            _ => 4,
        };
        content::insert_kana_combination_card(
            &mut *tx,
            &card_id,
            &deck_id,
            &combo.result,
            &combo.romaji,
            &combo.romaji,
            &extra.to_string(),
            difficulty,
            &format!("combination,{}", combo.kind),
            1000 + combo.sort_order,
            now,
        )
        .await?;
        cards_count += 1;

        let combo_id = format!("combo-{}-{}", combo.script, combo.result);
        content::insert_kana_combination(
            &mut *tx,
            &combo_id,
            &combo.script,
            &component_id(&combo.script, &combo.base_char),
            &component_id(&combo.script, &combo.small_char),
            &combo.result,
            &combo.romaji,
            &combo.kind,
            &card_id,
            combo.sort_order,
        )
        .await?;
    }

    // Aggiorna i card_id dei componenti derivati (dakuten/handakuten) con la carta della combinazione.
    for c in comps
        .iter()
        .filter(|c| c.kind == "dakuten" || c.kind == "handakuten")
    {
        content::update_component_card_id(
            &mut *tx,
            &kana_card_id(&c.script, &c.char),
            &component_id(&c.script, &c.char),
        )
        .await?;
    }

    // 5. Vocabolario
    for (idx, v) in vocab.iter().enumerate() {
        let card_id = format!("vocab-{:03}", idx + 1);
        let extra = json!({
            "word": v.word,
            "kanji": v.kanji,
            "pos": v.pos,
            "example_jp": v.example_jp,
            "example_it": v.example_it,
            "direction_meta": {
                "jp_it": {"prompt": "Cosa significa?", "answer": v.meaning_it},
                "it_jp": {"prompt": "Scrivi in giapponese", "answer": v.word}
            }
        });
        content::insert_vocab_card(
            &mut *tx,
            &card_id,
            &v.word,
            &v.meaning_it,
            &v.reading,
            &extra.to_string(),
            v.difficulty,
            &v.pos,
            idx as i64,
            now,
        )
        .await?;
        for dir in ["jp_it", "it_jp"] {
            content::insert_vocabulary_direction(&mut *tx, &card_id, dir).await?;
        }
        cards_count += 1;
    }

    // 6. Grammatica
    for (idx, g) in grammar.iter().enumerate() {
        let card_id = format!("grammar-{}", g.id);
        let extra = json!({
            "rules": g.rules,
            "examples": g.examples,
            "exception": g.exception,
            "comparison": g.comparison,
            "level": g.level,
            "structure": g.structure,
        });
        content::insert_grammar_card(
            &mut *tx,
            &card_id,
            &g.structure,
            &g.meaning_it,
            &extra.to_string(),
            g.difficulty,
            &g.level,
            idx as i64,
            now,
        )
        .await?;
        cards_count += 1;
    }

    tx.commit().await?;

    // Sanity check: 46 base per script
    debug_assert_eq!(HIRAGANA_BASE.len(), 46);
    debug_assert_eq!(KATAKANA_BASE.len(), 46);

    Ok(SeedReport {
        seeded: true,
        decks: seed_decks.len(),
        cards: cards_count,
        vocab: vocab.len(),
        grammar: grammar.len(),
        components: components_count,
        combinations: combos.len(),
    })
}
