//! Applicazione di una revisione (Memory Engine + Known Word Detection +
//! Writing Practice) in un'unica transazione, e recupero dei progressi.

use crate::db::{now_ms, Pool};
use crate::dto::review::{ReviewInput, ReviewOutcome};
use crate::dto::Validate;
use crate::engines::known_word::{self, KnownWordDecision};
use crate::engines::memory::{self, CardState, FsrsParams, MemoryState};
use crate::engines::writing::{self, WritingResult};
use crate::error::{ApiError, ApiResult};
use crate::models::{Card, CardProgress, ReviewHistory, WritingAttempt};
use crate::repositories::{cards, change_log, progress, review_history, writing_attempts};
use crate::services::settings::get_settings;

fn progress_from_row(row: &CardProgress, direction_valid: &str) -> CardProgress {
    let mut p = row.clone();
    if p.direction.is_empty() {
        p.direction = direction_valid.to_string();
    }
    p
}

fn handle_duplicate_review(existing: &ReviewHistory) -> ReviewOutcome {
    ReviewOutcome {
        history_id: existing.id.clone(),
        duplicate: true,
        card_id: existing.card_id.clone(),
        direction: existing.direction.clone(),
        rating: existing.rating as i32,
        rating_applied: existing.rating as i32,
        state_before: existing.state_before.clone(),
        state_after: existing.state_after.clone(),
        stage_after: memory::display_stage(
            CardState::from_str(&existing.state_after),
            existing.stability_after,
        )
        .to_string(),
        due_at: None,
        interval_days: existing.scheduled_days,
        stability: existing.stability_after,
        difficulty: existing.difficulty_after,
        known_word: KnownWordDecision {
            known_before: false,
            consolidate: false,
            consume_new_budget: true,
            count_as_learned: true,
            schedule_verification: true,
            explanation_it: "Revisione già registrata: nessun duplicato creato.".into(),
        },
        budget_refund: false,
        writing: None,
        conflict: false,
        progress_version: 0,
        explanation_it: "Revisione già registrata in precedenza (operazione idempotente).".into(),
    }
}

/// Applica una revisione in transazione: aggiorna `card_progress`, registra
/// `review_history` (append-only, idempotente sull'op_id) e `change_log`.
pub async fn apply_review(
    pool: &Pool,
    user_id: &str,
    input: &ReviewInput,
) -> ApiResult<ReviewOutcome> {
    input.validate()?;
    let rating = input.rating;

    let op_id = input
        .op_id
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    // Idempotenza: se la revisione esiste già per questo utente, restituiamo
    // l'esito senza duplicarla.
    if let Some(h) = review_history::find_by_id_and_user(pool, &op_id, user_id).await? {
        return Ok(handle_duplicate_review(&h));
    }

    let card = cards::find_by_id(pool, &input.card_id)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("Carta {} non trovata", input.card_id)))?;
    let is_vocab = card.kind == "vocab";
    let direction = if is_vocab {
        match input.direction.as_deref() {
            Some("it_jp") => "it_jp".to_string(),
            Some("jp_it") | None => "jp_it".to_string(),
            Some(other) => {
                return Err(ApiError::bad_request(format!(
                    "Direzione non valida: {other}"
                )))
            }
        }
    } else {
        "default".to_string()
    };

    let settings = get_settings(pool, user_id).await?;
    let _ = settings;
    let reviewed_at = input.reviewed_at.unwrap_or_else(now_ms);
    let elapsed_ms = input.elapsed_ms.clamp(0, 3_600_000);

    // --- Writing Practice (solo it→jp per i vocaboli, o mazzi kana se abilitato) ---
    let mut writing_result: Option<WritingResult> = None;
    let mut effective_rating = rating;
    let card_extra: serde_json::Value =
        serde_json::from_str(&card.extra).unwrap_or(serde_json::Value::Null);
    let writing_active = input.writing_input.is_some()
        && ((is_vocab && direction == "it_jp")
            || (card.kind == "kana" || card.kind == "kana_combination"));
    if writing_active {
        let forms = writing_expected_forms(&card, &card_extra, is_vocab);
        let script = if is_vocab {
            "mixed"
        } else {
            card_extra
                .get("script")
                .and_then(|v| v.as_str())
                .unwrap_or("hiragana")
        };
        let text = input.writing_input.clone().unwrap_or_default();
        let result = writing::check_writing(&forms, &text, script);
        if !result.correct {
            // Un errore ortografico non azzera il significato: massimo "Difficile".
            effective_rating = effective_rating.min(memory::HARD);
        }
        // Stesso id della revisione: «Annulla» può rimuovere entrambi.
        let attempt = WritingAttempt {
            id: op_id.clone(),
            user_id: user_id.to_string(),
            card_id: card.id.clone(),
            direction: direction.clone(),
            input: text,
            expected: result.expected.clone(),
            is_correct: if result.correct { 1 } else { 0 },
            error_types: serde_json::to_string(&result.error_types)?,
            diff: serde_json::to_string(&result.diff)?,
            created_at: reviewed_at,
        };
        let _ = writing_attempts::insert(pool, &attempt).await;
        writing_result = Some(result);
    }

    // --- Stato attuale ---
    let existing_progress =
        progress::find_by_user_card_direction(pool, user_id, &card.id, &direction).await?;
    let progress_row = existing_progress
        .as_ref()
        .map(|p| progress_from_row(p, &direction));

    let first_exposure = match &progress_row {
        None => true,
        Some(p) => p.state == "new" && p.reps == 0 && p.origin == "new",
    };

    let known_word = known_word::decide(&card.kind, &direction, first_exposure, effective_rating);
    let budget_refund = first_exposure && known_word.known_before;

    let mem = match &progress_row {
        Some(p) => MemoryState {
            state: CardState::from_str(&p.state),
            stability: p.stability,
            difficulty: p.difficulty,
            reps: p.reps,
            lapses: p.lapses,
            last_review_at: p.last_review_at,
            scheduled_days: p.scheduled_days,
        },
        None => MemoryState::default(),
    };

    let params = FsrsParams::default();
    let unchanged = input.free_mode || input.was_early;

    // Stato risultante
    let (new_state, due_at, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, interval_days) =
        if unchanged {
            (
                mem.state,
                progress_row.as_ref().and_then(|p| p.due_at),
                mem.stability,
                mem.difficulty,
                mem.scheduled_days,
                mem.scheduled_days,
                mem.reps,
                mem.lapses,
                0.0,
            )
        } else {
            let res = memory::schedule(&params, &mem, effective_rating, reviewed_at);
            (
                res.state,
                Some(res.due_at),
                res.stability,
                res.difficulty,
                res.elapsed_days,
                res.scheduled_days,
                res.reps,
                res.lapses,
                res.interval_days,
            )
        };
    let _ = elapsed_days;

    let now = now_ms();
    let mut tx = pool.begin().await?;
    let new_version = progress_row.as_ref().map(|p| p.version + 1).unwrap_or(1);
    let progress_id = progress_row
        .as_ref()
        .map(|p| p.id.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let origin = match &progress_row {
        Some(p) => {
            if first_exposure {
                if known_word.known_before {
                    "existing".to_string()
                } else {
                    "learned".to_string()
                }
            } else if p.origin == "new" {
                "learned".to_string()
            } else {
                p.origin.clone()
            }
        }
        None => {
            if known_word.known_before {
                "existing".to_string()
            } else {
                "learned".to_string()
            }
        }
    };
    let known_before_flag = progress_row
        .as_ref()
        .map(|p| p.known_before)
        .unwrap_or(0)
        .max(if known_word.known_before { 1 } else { 0 });
    let prev_count = progress_row.as_ref().map(|p| p.review_count).unwrap_or(0);
    let prev_avg = progress_row
        .as_ref()
        .map(|p| p.avg_response_ms)
        .unwrap_or(0);
    let new_review_count = if unchanged {
        prev_count
    } else {
        prev_count + 1
    };
    let new_avg = if elapsed_ms > 0 && !unchanged {
        ((prev_avg * prev_count + elapsed_ms) / (prev_count + 1).max(1)) as i64
    } else {
        prev_avg
    };
    let last_review_at = if unchanged {
        progress_row.as_ref().and_then(|p| p.last_review_at)
    } else {
        Some(
            reviewed_at
                .max(
                    progress_row
                        .as_ref()
                        .and_then(|p| p.last_review_at)
                        .unwrap_or(0),
                ),
        )
    };

    if progress_row.is_some() {
        let updated = CardProgress {
            id: progress_id.clone(),
            user_id: user_id.to_string(),
            card_id: card.id.clone(),
            direction: direction.clone(),
            state: new_state.as_str().to_string(),
            due_at,
            stability,
            difficulty,
            elapsed_days,
            scheduled_days,
            reps,
            lapses,
            review_count: new_review_count,
            last_review_at,
            avg_response_ms: new_avg,
            known_before: known_before_flag,
            origin: origin.clone(),
            version: new_version,
            updated_at: now,
        };
        progress::update_after_review(&mut *tx, &updated).await?;
    } else {
        let inserted = CardProgress {
            id: progress_id.clone(),
            user_id: user_id.to_string(),
            card_id: card.id.clone(),
            direction: direction.clone(),
            state: new_state.as_str().to_string(),
            due_at,
            stability,
            difficulty,
            elapsed_days,
            scheduled_days,
            reps,
            lapses,
            review_count: new_review_count,
            last_review_at,
            avg_response_ms: new_avg,
            known_before: known_before_flag,
            origin,
            version: new_version,
            updated_at: now,
        };
        progress::insert(&mut *tx, &inserted).await?;
    }

    let state_before_str = mem.state.as_str().to_string();
    let state_after_str = new_state.as_str().to_string();
    let sched_days_history = if unchanged { 0.0 } else { scheduled_days };

    let history = ReviewHistory {
        id: op_id.clone(),
        user_id: user_id.to_string(),
        card_id: card.id.clone(),
        direction: direction.clone(),
        session_id: input.session_id.clone(),
        rating: effective_rating as i64,
        state_before: state_before_str.clone(),
        state_after: state_after_str.clone(),
        stability_after: stability,
        difficulty_after: difficulty,
        elapsed_ms,
        scheduled_days: sched_days_history,
        reviewed_at,
        was_early: if input.was_early { 1 } else { 0 },
        free_mode: if input.free_mode { 1 } else { 0 },
        device_id: input.device_id.clone(),
        created_at: now,
    };
    review_history::insert(&mut *tx, &history).await?;

    change_log::insert(
        &mut *tx,
        &uuid::Uuid::new_v4().to_string(),
        user_id,
        "card_progress",
        &progress_id,
        new_version,
        "review",
        now,
        input.device_id.clone().unwrap_or_default().as_str(),
    )
    .await?;

    tx.commit().await?;

    // Conflitto di versione (rebase di una revisione offline su stato più recente).
    let conflict = input
        .base_version
        .map(|bv| bv != progress_row.as_ref().map(|p| p.version).unwrap_or(0))
        .unwrap_or(false);

    let stage_after = memory::display_stage(new_state, stability).to_string();
    let mut explanation = String::new();
    if unchanged {
        explanation
            .push_str("Modalità libera/studio anticipato: la scadenza originale non è stata modificata. ");
    } else if interval_days >= 1.0 {
        explanation.push_str(&format!(
            "Prossima revisione tra {:.0} {} (stabilità {:.1} giorni).",
            interval_days,
            if interval_days.round() == 1.0 {
                "giorno"
            } else {
                "giorni"
            },
            stability
        ));
    } else {
        explanation.push_str(&format!(
            "Carta in {}: ripassala tra {:.0} minuti.",
            if new_state == CardState::Relearning {
                "recupero"
            } else {
                "apprendimento"
            },
            interval_days * 1440.0
        ));
    }
    if !known_word.explanation_it.is_empty() {
        explanation.push(' ');
        explanation.push_str(&known_word.explanation_it);
    }
    if let Some(w) = &writing_result {
        explanation.push(' ');
        explanation.push_str(&w.explanation_it);
        if !w.correct && rating > effective_rating {
            explanation.push_str(" La valutazione è stata limitata a «Difficile» perché il significato è riconosciuto ma la scrittura no.");
        }
    }

    Ok(ReviewOutcome {
        history_id: op_id,
        duplicate: false,
        card_id: card.id.clone(),
        direction,
        rating,
        rating_applied: effective_rating,
        state_before: state_before_str,
        state_after: state_after_str,
        stage_after,
        due_at,
        interval_days,
        stability,
        difficulty,
        known_word,
        budget_refund,
        writing: writing_result,
        conflict,
        progress_version: new_version,
        explanation_it: explanation,
    })
}

/// Forme accettate per la scrittura di una carta.
pub fn writing_expected_forms(
    card: &Card,
    extra: &serde_json::Value,
    is_vocab: bool,
) -> Vec<String> {
    let mut forms = Vec::new();
    let mut push = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && !forms.iter().any(|f| f == s) {
            forms.push(s.to_string());
        }
    };
    if is_vocab {
        push(&card.front);
        push(&card.reading);
        if let Some(kanji) = extra.get("kanji").and_then(|v| v.as_str()) {
            push(kanji);
        }
    } else {
        push(&card.front);
    }
    forms
}

/// Restituisce i progressi di una carta (per la risposta di sessione).
pub async fn get_progress(
    pool: &Pool,
    user_id: &str,
    card_id: &str,
    direction: &str,
) -> ApiResult<Option<CardProgress>> {
    progress::find_by_user_card_direction(pool, user_id, card_id, direction).await
}
