//! Test di posizionamento: campione di carte e registrazione degli esiti.

use crate::db::{now_ms, Pool};
use crate::dto::placement::{
    PlacementDeckResult, PlacementItem, PlacementSampleResponse, PlacementSubmitRequest,
    PlacementSubmitResponse,
};
use crate::error::ApiResult;
use crate::models::{Card, CardProgress};
use crate::repositories::{cards, decks, placement, progress};
use rand::seq::SliceRandom;
use std::collections::HashMap;

pub async fn placement_sample(
    pool: &Pool,
    level: Option<&str>,
) -> ApiResult<PlacementSampleResponse> {
    let all_cards = cards::list_all(pool).await?;
    let all_decks = decks::list(pool).await?;
    let slug_by_deck: HashMap<String, String> = all_decks
        .iter()
        .map(|d| (d.id.clone(), d.slug.clone()))
        .collect();
    let mut rng = rand::thread_rng();
    let advanced = matches!(
        level,
        Some("advanced") | Some("knows_some_vocab") | Some("knows_both")
    );

    let mut pick = |pred: Box<dyn Fn(&Card) -> bool>, n: usize, out: &mut Vec<Card>| {
        let mut pool: Vec<Card> = all_cards.iter().filter(|c| pred(c)).cloned().collect();
        pool.shuffle(&mut rng);
        out.extend(pool.into_iter().take(n));
    };

    // Non si interroga su ciò che il livello scelto dichiara già conosciuto.
    let knows_hira = matches!(
        level,
        Some("knows_hiragana" | "knows_both" | "knows_some_vocab" | "advanced")
    );
    let knows_kata = matches!(
        level,
        Some("knows_katakana" | "knows_both" | "knows_some_vocab" | "advanced")
    );
    // «Utente avanzato» ha già i vocaboli facili (difficoltà <= 2) segnati.
    let vocab_difficulty = if level == Some("advanced") { 3..=4 } else { 1..=3 };

    let mut selected: Vec<Card> = Vec::new();
    let hira_n = if advanced { 6 } else { 8 };
    pick(
        Box::new(|c| c.kind == "kana" && c.tags == "base" && c.id.starts_with("hiragana-")),
        if knows_hira { 0 } else { hira_n },
        &mut selected,
    );
    pick(
        Box::new(|c| c.kind == "kana" && c.tags == "base" && c.id.starts_with("katakana-")),
        if knows_kata { 0 } else { hira_n },
        &mut selected,
    );
    pick(
        Box::new(move |c| c.kind == "vocab" && vocab_difficulty.contains(&c.difficulty)),
        8,
        &mut selected,
    );
    if advanced {
        pick(
            Box::new(|c| c.kind == "grammar" && c.difficulty <= 2),
            4,
            &mut selected,
        );
    }

    let items: Vec<PlacementItem> = selected
        .iter()
        .map(|c| {
            let extra: serde_json::Value =
                serde_json::from_str(&c.extra).unwrap_or(serde_json::Value::Null);
            PlacementItem {
                card_id: c.id.clone(),
                deck_slug: slug_by_deck.get(&c.deck_id).cloned().unwrap_or_default(),
                kind: c.kind.clone(),
                direction: if c.kind == "vocab" {
                    "jp_it".into()
                } else {
                    "default".into()
                },
                front: c.front.clone(),
                back: c.back.clone(),
                reading: c.reading.clone(),
                extra,
            }
        })
        .collect();
    let total = items.len();
    Ok(PlacementSampleResponse { items, total })
}

pub async fn placement_submit(
    pool: &Pool,
    user_id: &str,
    req: &PlacementSubmitRequest,
) -> ApiResult<PlacementSubmitResponse> {
    let now = now_ms();
    let all_cards = cards::list_all(pool).await?;
    let card_map: HashMap<&str, &Card> = all_cards.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut correct_count = 0usize;
    let mut total = 0usize;
    let mut by_deck: HashMap<String, (usize, usize)> = HashMap::new();
    let all_decks = decks::list(pool).await?;
    let slug_by_deck: HashMap<String, String> = all_decks
        .iter()
        .map(|d| (d.id.clone(), d.slug.clone()))
        .collect();

    for ans in &req.answers {
        let Some(card) = card_map.get(ans.card_id.as_str()) else {
            continue;
        };
        total += 1;
        let slug = slug_by_deck.get(&card.deck_id).cloned().unwrap_or_default();
        let entry = by_deck.entry(slug).or_insert((0, 0));
        entry.1 += 1;
        if ans.correct {
            entry.0 += 1;
        }
        let direction = if card.kind == "vocab" {
            match ans.direction.as_deref() {
                Some("it_jp") => "it_jp",
                _ => "jp_it",
            }
        } else {
            "default"
        };
        placement::insert(
            pool,
            &uuid::Uuid::new_v4().to_string(),
            user_id,
            &card.id,
            direction,
            ans.correct,
            now,
        )
        .await?;
        if !ans.correct {
            continue;
        }
        correct_count += 1;
        // Contenuto già conosciuto: origin = placement (non conta come appreso).
        if progress::find_by_user_card_direction(pool, user_id, &card.id, direction)
            .await?
            .is_none()
        {
            let stability = 3.0 + card.difficulty as f64 * 3.0;
            let due = now + (stability * 86_400_000.0) as i64;
            let row = CardProgress {
                id: uuid::Uuid::new_v4().to_string(),
                user_id: user_id.to_string(),
                card_id: card.id.clone(),
                direction: direction.to_string(),
                state: "review".to_string(),
                due_at: Some(due),
                stability,
                difficulty: 5.0,
                elapsed_days: 0.0,
                scheduled_days: stability,
                reps: 1,
                lapses: 0,
                review_count: 0,
                last_review_at: None,
                avg_response_ms: 0,
                known_before: 1,
                origin: "placement".to_string(),
                version: 1,
                updated_at: now,
            };
            progress::insert(pool, &row).await?;
        }
    }

    let deck_summary: Vec<PlacementDeckResult> = by_deck
        .iter()
        .map(|(slug, (c, t))| PlacementDeckResult {
            slug: slug.clone(),
            correct: *c,
            total: *t,
        })
        .collect();
    Ok(PlacementSubmitResponse {
        total,
        correct: correct_count,
        marked_as_known: correct_count,
        by_deck: deck_summary,
        note: "I contenuti individuati come già conosciuti non consumano il budget delle nuove carte e non vengono conteggiati come appresi con Fudatomo; saranno verificati più avanti.".to_string(),
    })
}
