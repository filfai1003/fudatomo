//! Riepilogo dei mazzi, conteggi e regole di sblocco progressivo.

use crate::db::Pool;
use crate::dto::bootstrap::{DeckCounts, DeckSummary};
use crate::error::ApiResult;
use crate::models::{Card, CardProgress, UserSettings};
use crate::repositories::{cards, decks, kana, progress};
use crate::services::content::OnboardingLevel;
use crate::services::MATURE_DAYS;
use std::collections::{HashMap, HashSet};

pub fn card_category(card: &Card) -> &str {
    // per i kana la categoria è nel tag; per gli altri non serve
    if card.kind == "kana" {
        match card.tags.as_str() {
            "base" => "base",
            "small" => "small",
            "sokuon" => "sokuon",
            _ => "base",
        }
    } else {
        ""
    }
}

/// Conteggi per mazzo e stato di sblocco.
pub async fn compute_deck_summaries(
    pool: &Pool,
    user_id: &str,
    settings: &UserSettings,
    onboarding_level: &str,
    now: i64,
) -> ApiResult<Vec<DeckSummary>> {
    let all_decks = decks::list(pool).await?;
    let all_cards = cards::list_all(pool).await?;
    let progress = progress::list_by_user(pool, user_id).await?;

    let progress_by_card: HashMap<&str, &CardProgress> = progress
        .iter()
        .filter(|p| p.direction == "default" || p.direction == "jp_it" || p.direction == "it_jp")
        .map(|p| (p.card_id.as_str(), p))
        .collect();
    // Una carta è "disponibile" (appresa, conosciuta prima o posizionata) se ha un
    // progresso attivo in qualsiasi direzione. Le conoscenze pregresse (origin
    // existing/placement) non contano come apprese con Fudatomo nei conteggi.
    let mut card_learned: HashSet<&str> = HashSet::new();
    for p in &progress {
        if p.state != "new" && p.origin != "new" {
            card_learned.insert(p.card_id.as_str());
        }
    }

    // Base hiragana imparati (per sblocco)
    let hira_base_learned = all_cards
        .iter()
        .filter(|c| c.kind == "kana" && c.tags == "base" && c.id.starts_with("hiragana-"))
        .filter(|c| card_learned.contains(c.id.as_str()))
        .count();
    let vocab_learned = all_cards
        .iter()
        .filter(|c| c.kind == "vocab")
        .filter(|c| {
            progress
                .iter()
                .any(|p| p.card_id == c.id && p.state != "new" && p.origin != "placement")
        })
        .count();

    // Chi dichiara di conoscere già i katakana deve poter aprire il loro mazzo.
    let kata_base_learned = all_cards
        .iter()
        .filter(|c| c.kind == "kana" && c.tags == "base" && c.id.starts_with("katakana-"))
        .filter(|c| card_learned.contains(c.id.as_str()))
        .count();

    let level = OnboardingLevel::from_str(onboarding_level);
    let skip = settings.skip_prerequisites || level.implies_prerequisites();

    // Componenti kana disponibili per calcolare le combinazioni sbloccate.
    let learned_ids: HashSet<&str> = card_learned.clone();
    let components = kana::components_unlock(pool).await?;
    let comp_available: HashMap<String, bool> = components
        .iter()
        .map(|(id, ch, script, unlocked)| {
            let card_id = format!("{script}-{ch}");
            (id.clone(), *unlocked != 0 || learned_ids.contains(card_id.as_str()))
        })
        .collect();
    let combos_rows = kana::combinations_with_components(pool).await?;
    let combo_eligible: HashSet<String> = combos_rows
        .iter()
        .filter(|(_, base, small, _)| {
            comp_available.get(base).copied().unwrap_or(false)
                && comp_available.get(small).copied().unwrap_or(false)
        })
        .map(|(id, _, _, _)| id.clone())
        .collect();

    let mut out = Vec::new();
    for deck in &all_decks {
        let deck_cards: Vec<&Card> = all_cards.iter().filter(|c| c.deck_id == deck.id).collect();
        let mut counts = DeckCounts::default();
        counts.total_cards = deck_cards.len();
        counts.base_cards = deck_cards
            .iter()
            .filter(|c| c.kind == "kana" && c.tags == "base")
            .count();
        if counts.base_cards == 0 && deck.kind == "vocab" {
            counts.base_cards = deck_cards.len();
        }
        if counts.base_cards == 0 && deck.kind == "grammar" {
            counts.base_cards = deck_cards.len();
        }

        // Per ciascuna carta: progressi "principali" (jp_it per vocab, default per il resto)
        for card in &deck_cards {
            if card.kind == "kana_combination" {
                counts.combinations_total += 1;
                // id combinazione = "combo-{script}-{result}"
                let script = if card.id.starts_with("katakana-") {
                    "katakana"
                } else {
                    "hiragana"
                };
                let combo_id = format!("combo-{script}-{}", card.front);
                if combo_eligible.contains(&combo_id) {
                    counts.combinations_unlocked += 1;
                }
            }
            let dirs: Vec<&str> = if card.kind == "vocab" {
                vec!["jp_it", "it_jp"]
            } else {
                vec!["default"]
            };
            for dir in dirs {
                if let Some(p) = progress_by_card
                    .get(card.id.as_str())
                    .filter(|p| p.direction == dir)
                {
                    let active = p.state != "new"
                        && (p.review_count > 0
                            || p.origin == "existing"
                            || p.origin == "placement");
                    if active {
                        match p.origin.as_str() {
                            "learned" => counts.learned_new += 1,
                            "existing" => counts.known_existing += 1,
                            "placement" => counts.placement += 1,
                            _ => {}
                        }
                        if p.stability >= MATURE_DAYS {
                            counts.matured += 1;
                        }
                    }
                }
            }
        }
        counts.new_learned_total = progress
            .iter()
            .filter(|p| p.origin == "learned" && p.state != "new")
            .filter(|p| deck_cards.iter().any(|c| c.id == p.card_id))
            .count();
        counts.due = deck_cards
            .iter()
            .filter(|c| {
                progress.iter().any(|p| {
                    p.card_id == c.id
                        && p.state != "new"
                        && p.state != "learning"
                        && p.due_at.map(|d| d <= now).unwrap_or(false)
                })
            })
            .count();

        let unlocked = match deck.slug.as_str() {
            "hiragana" => true,
            "katakana" => skip || hira_base_learned >= 46 || kata_base_learned >= 46,
            "vocabolario" => skip || hira_base_learned >= 46,
            "grammatica" => skip || vocab_learned >= 10,
            _ => true,
        };
        let unlock_reason = if unlocked {
            String::new()
        } else if deck.slug == "grammatica" {
            format!(
                "Impara almeno 10 vocaboli per sbloccare la Grammatica (attuali: {}).",
                vocab_learned
            )
        } else {
            format!(
                "Completa i 46 Hiragana di base per sbloccare (attuali: {}).",
                hira_base_learned
            )
        };
        out.push(DeckSummary {
            id: deck.id.clone(),
            slug: deck.slug.clone(),
            name: deck.name.clone(),
            description: deck.description.clone(),
            kind: deck.kind.clone(),
            sort_order: deck.sort_order,
            unlock_rule: serde_json::from_str::<serde_json::Value>(&deck.unlock_rule)
                .unwrap_or(serde_json::Value::Null),
            unlocked,
            unlock_reason,
            counts,
        });
    }
    Ok(out)
}
