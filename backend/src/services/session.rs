//! Ciclo di vita delle sessioni di studio persistenti: creazione, ripresa,
//! risposta, pausa, completamento e abbandono.

use crate::db::{now_ms, Pool};
use crate::dto::sessions::{
    ActiveSessionResponse, AnswerRequest, AnswerResponse, AnswerSession, AnswerSessionSummary,
    CreateSessionRequest, SessionResultSummary, SessionState, SessionView, UndoSnapshot,
};
use crate::engines::load::{self, DayMode};
use crate::engines::session::{build_queue, requeue_item, Candidate, QueueConfig};
use crate::error::{ApiError, ApiResult};
use crate::models::{Card, CardProgress, StudySession, User};
use crate::repositories::{
    cards, change_log, kana, metrics, progress, review_history, sessions, writing_attempts,
};
use crate::services::deck::compute_deck_summaries;
use crate::services::review::{apply_review, get_progress};
use crate::services::settings::get_settings;
use crate::services::stats::{compute_plan_for_today, new_used_today};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

pub fn session_view(row: &StudySession) -> SessionView {
    let state: SessionState = serde_json::from_str(&row.state).unwrap_or_default();
    let plan: Value = serde_json::from_str(&row.plan).unwrap_or(Value::Null);
    let deck_ids: Value = serde_json::from_str(&row.deck_ids).unwrap_or_else(|_| json!([]));
    SessionView {
        id: row.id.clone(),
        kind: row.kind.clone(),
        deck_ids,
        status: row.status.clone(),
        plan,
        current: state.queue.first().cloned(),
        remaining: state.queue.len(),
        answered: state.answered,
        started_at: row.started_at,
        ended_at: row.ended_at,
        updated_at: row.updated_at,
        version: row.version,
        state,
        resumed: None,
    }
}

async fn load_session(pool: &Pool, user_id: &str, id: &str) -> ApiResult<StudySession> {
    sessions::find_by_id(pool, user_id, id)
        .await?
        .ok_or_else(|| ApiError::not_found("Sessione non trovata"))
}

fn day_mode_from_str(s: &str) -> Option<DayMode> {
    match s {
        "light" | "leggera" => Some(DayMode::Light),
        "intensive" | "intensiva" => Some(DayMode::Intensive),
        "pause" | "pausa" => Some(DayMode::Pause),
        "standard" => Some(DayMode::Standard),
        _ => None,
    }
}

pub async fn create_session(
    pool: &Pool,
    user: &User,
    body: &CreateSessionRequest,
) -> ApiResult<SessionView> {
    let user_id = &user.id;
    let now = now_ms();
    let resume = body.resume.unwrap_or(true);

    // Ripresa della sessione interrotta (pausa o chiusura dell'app).
    if resume {
        if let Some(row) = sessions::find_active(pool, user_id).await? {
            let mut view = session_view(&row);
            view.resumed = Some(true);
            return Ok(view);
        }
    }

    let settings = get_settings(pool, user_id).await?;
    let all_decks = crate::repositories::decks::list(pool).await?;
    let deck_summaries =
        compute_deck_summaries(pool, user_id, &settings, &user.onboarding_level, now).await?;
    let unlocked_slugs: HashSet<String> = deck_summaries
        .iter()
        .filter(|d| d.unlocked)
        .map(|d| d.slug.clone())
        .collect();

    let mut notes: Vec<String> = Vec::new();
    let requested: Vec<String> = if body.deck_slugs.is_empty() {
        all_decks.iter().map(|d| d.slug.clone()).collect()
    } else {
        body.deck_slugs.clone()
    };
    let mut deck_slugs: Vec<String> = Vec::new();
    for slug in requested {
        if !all_decks.iter().any(|d| d.slug == slug) {
            return Err(ApiError::bad_request(format!("Mazzo sconosciuto: {slug}")));
        }
        if !unlocked_slugs.contains(&slug) {
            let name = all_decks
                .iter()
                .find(|d| d.slug == slug)
                .map(|d| d.name.clone())
                .unwrap_or(slug.clone());
            notes.push(format!(
                "Il mazzo {name} è ancora bloccato e non è stato incluso."
            ));
            continue;
        }
        if !deck_slugs.contains(&slug) {
            deck_slugs.push(slug);
        }
    }
    if deck_slugs.is_empty() {
        return Err(ApiError::bad_request(
            "Nessun mazzo disponibile. Completa i prerequisiti oppure attiva «Salta prerequisiti» nelle impostazioni.",
        ));
    }

    // Piano e capacità
    let (capacity, mut budget, plan_day_mode) =
        compute_plan_for_today(pool, user_id, &settings, now).await?;
    let mut day_mode = plan_day_mode;
    if body.free_mode {
        day_mode = DayMode::Standard;
    } else if let Some(m) = body.mode.as_deref().and_then(day_mode_from_str) {
        day_mode = m;
    }
    if day_mode != plan_day_mode {
        let recent_capacities = metrics::recent_capacities(pool, user_id, 7).await?;
        budget = load::compute_budget(
            &settings.new_cards_per_day,
            capacity.capacity,
            &recent_capacities,
            day_mode,
        );
    }

    let used_today = new_used_today(pool, user_id, now).await?;
    let new_extra = if body.free_mode {
        0
    } else {
        body.new_extra.min(10)
    };

    let time_limit_ms: Option<i64> = if body.free_mode {
        None
    } else if let Some(m) = body.time_limit_minutes {
        Some(m as i64 * 60_000)
    } else if day_mode == DayMode::Intensive {
        None
    } else {
        Some(settings.daily_minutes as i64 * 60_000)
    };

    // Nuove carte disponibili per mazzo
    let mut new_available: HashMap<String, u32> = HashMap::new();
    let mut new_available_daily: HashMap<String, u32> = HashMap::new();
    for d in &budget.decks {
        if !deck_slugs.contains(&d.slug) {
            continue;
        }
        if body.free_mode {
            new_available.insert(d.slug.clone(), 0);
            continue;
        }
        let used = used_today.get(&d.slug).copied().unwrap_or(0);
        let daily = d.budget.saturating_sub(used);
        new_available_daily.insert(d.slug.clone(), daily);
        new_available.insert(d.slug.clone(), daily + new_extra.max(0));
    }
    if new_extra > 0 {
        notes.push(format!(
            "Fino a {} nuove carte extra per mazzo oltre il programma giornaliero: saranno contrassegnate come «extra».",
            new_extra
        ));
    }

    // Candidati
    let all_cards = cards::list_all(pool).await?;
    let progress = progress::list_by_user(pool, user_id).await?;
    let progress_map: HashMap<(String, String), &CardProgress> = progress
        .iter()
        .map(|p| ((p.card_id.clone(), p.direction.clone()), p))
        .collect();

    // Disponibilità dei componenti kana per le combinazioni dinamiche
    let components = kana::components_unlock(pool).await?;
    let learned_cards: HashSet<&str> = progress
        .iter()
        .filter(|p| p.state != "new" && p.origin != "new")
        .map(|p| p.card_id.as_str())
        .collect();
    let comp_available: HashMap<String, bool> = components
        .iter()
        .map(|(id, ch, script, unlocked)| {
            let card_id = format!("{script}-{ch}");
            (
                id.clone(),
                *unlocked != 0 || learned_cards.contains(card_id.as_str()),
            )
        })
        .collect();
    let combos = kana::combinations_for_session(pool).await?;
    let combo_eligible: HashSet<String> = combos
        .iter()
        .filter(|(_, base, small, _)| {
            comp_available.get(base).copied().unwrap_or(false)
                && comp_available.get(small).copied().unwrap_or(false)
        })
        .map(|(id, _, _, _)| id.clone())
        .collect();

    let deck_order: HashMap<&str, (i64, &str)> = all_decks
        .iter()
        .map(|d| (d.id.as_str(), (d.sort_order, d.slug.as_str())))
        .collect();
    let mut ordered_cards: Vec<&Card> = all_cards
        .iter()
        .filter(|c| {
            deck_order
                .get(c.deck_id.as_str())
                .map(|(_, slug)| deck_slugs.iter().any(|s| s == slug))
                .unwrap_or(false)
        })
        .collect();
    // Le combinazioni kana eleggibili vengono ordinate subito dopo la loro carta base,
    // così sono introdotte dinamicamente appena i componenti sono disponibili.
    let combo_sort_key = |c: &Card| -> (i64, i64) {
        if c.kind == "kana_combination" {
            if let Ok(v) = serde_json::from_str::<Value>(&c.extra) {
                if let Some(base_id) = v.get("base_card_id").and_then(|x| x.as_str()) {
                    if let Some(base) = all_cards.iter().find(|x| x.id == base_id) {
                        return (base.sort_order, 1);
                    }
                }
            }
        }
        (c.sort_order, 0)
    };
    ordered_cards.sort_by(|a, b| {
        let oa = deck_order.get(a.deck_id.as_str()).map(|x| x.0).unwrap_or(0);
        let ob = deck_order.get(b.deck_id.as_str()).map(|x| x.0).unwrap_or(0);
        let ka = combo_sort_key(a);
        let kb = combo_sort_key(b);
        oa.cmp(&ob)
            .then(ka.cmp(&kb))
            .then(a.id.cmp(&b.id))
    });

    let vocab_directions: Vec<(String, f64)> = settings.vocab_directions();
    let directions_enabled: HashSet<String> = vocab_directions.iter().map(|(d, _)| d.clone()).collect();

    let mut candidates: Vec<Candidate> = Vec::new();
    for card in &ordered_cards {
        let slug = deck_order
            .get(card.deck_id.as_str())
            .map(|x| x.1)
            .unwrap_or("")
            .to_string();
        let card_extra: Value = serde_json::from_str(&card.extra).unwrap_or(Value::Null);

        if card.kind == "kana_combination" {
            let script = card_extra
                .get("script")
                .and_then(|v| v.as_str())
                .unwrap_or("hiragana");
            let combo_id = format!("combo-{script}-{}", card.front);
            let eligible = combo_eligible.contains(&combo_id);
            let p = progress_map.get(&(card.id.clone(), "default".to_string()));
            candidates.push(Candidate {
                card_id: card.id.clone(),
                deck_slug: slug.clone(),
                direction: "default".into(),
                card_kind: card.kind.clone(),
                state: p.map(|p| p.state.clone()).unwrap_or_else(|| "new".into()),
                due_at: p.and_then(|p| p.due_at),
                stability: p.map(|p| p.stability).unwrap_or(0.0),
                lapses: p.map(|p| p.lapses).unwrap_or(0),
                reps: p.map(|p| p.reps).unwrap_or(0),
                origin: p.map(|p| p.origin.clone()).unwrap_or_else(|| "new".into()),
                combo_eligible: eligible,
                direction_weight: 1.0,
            });
            continue;
        }

        if card.kind == "vocab" {
            for (dir, weight) in &vocab_directions {
                let p = progress_map.get(&(card.id.clone(), dir.clone()));
                candidates.push(Candidate {
                    card_id: card.id.clone(),
                    deck_slug: slug.clone(),
                    direction: dir.clone(),
                    card_kind: card.kind.clone(),
                    state: p.map(|p| p.state.clone()).unwrap_or_else(|| "new".into()),
                    due_at: p.and_then(|p| p.due_at),
                    stability: p.map(|p| p.stability).unwrap_or(0.0),
                    lapses: p.map(|p| p.lapses).unwrap_or(0),
                    reps: p.map(|p| p.reps).unwrap_or(0),
                    origin: p.map(|p| p.origin.clone()).unwrap_or_else(|| "new".into()),
                    combo_eligible: true,
                    direction_weight: *weight,
                });
            }
            continue;
        }

        let p = progress_map.get(&(card.id.clone(), "default".to_string()));
        candidates.push(Candidate {
            card_id: card.id.clone(),
            deck_slug: slug.clone(),
            direction: "default".into(),
            card_kind: card.kind.clone(),
            state: p.map(|p| p.state.clone()).unwrap_or_else(|| "new".into()),
            due_at: p.and_then(|p| p.due_at),
            stability: p.map(|p| p.stability).unwrap_or(0.0),
            lapses: p.map(|p| p.lapses).unwrap_or(0),
            reps: p.map(|p| p.reps).unwrap_or(0),
            origin: p.map(|p| p.origin.clone()).unwrap_or_else(|| "new".into()),
            combo_eligible: true,
            direction_weight: 1.0,
        });
    }

    // Limite giornaliero arretrati: prima di oggi (inizio giornata UTC)
    let day_ms = 86_400_000i64;
    let today_start = now - now.rem_euclid(day_ms);
    let avg_ms = 5500.0f64;
    let mut max_reviews = capacity.review_capacity;
    if let Some(limit) = time_limit_ms {
        let by_time = ((limit as f64) / avg_ms).floor().max(5.0) as u32;
        max_reviews = max_reviews.min(by_time);
    }
    max_reviews = max_reviews.max(5);

    let mut cfg = QueueConfig {
        now_ms: now,
        max_reviews,
        overdue_cutoff_ms: today_start,
        overdue_recovery_cap: if body.free_mode {
            None
        } else {
            Some(capacity.overdue_recovery_cap)
        },
        new_available,
        initial_new_used: used_today.clone(),
        directions_enabled,
        include_new: !body.free_mode,
        include_early: body.include_early || body.free_mode,
        free_mode: body.free_mode,
        reviews_first: budget.reviews_first && !body.free_mode,
        max_items: 300,
        interleave_new_every: 3,
    };
    if body.free_mode {
        // modalità libera: nessun budget nuovo, solo carte già in studio e future
        cfg.include_new = false;
        cfg.max_reviews = max_reviews.max(20);
    }

    let mut build = build_queue(&candidates, &cfg);

    // Distingui le nuove carte extra oltre il budget giornaliero.
    if new_extra > 0 {
        let mut seen_new_per_deck: HashMap<String, u32> = HashMap::new();
        for item in build.items.iter_mut() {
            if item.is_new {
                let count = seen_new_per_deck.entry(item.deck_slug.clone()).or_insert(0);
                let daily = new_available_daily
                    .get(&item.deck_slug)
                    .copied()
                    .unwrap_or(0);
                if *count >= daily {
                    item.is_extra = true;
                }
                *count += 1;
            }
        }
    }

    notes.extend(build.notes.clone());
    for d in &budget.decisions {
        notes.push(format!("{} — {}", d.title, d.detail));
    }
    let extra_count = build.items.iter().filter(|i| i.is_extra).count();
    if extra_count > 0 {
        notes.push(format!(
            "{extra_count} nuove carte extra fuori dal programma giornaliero."
        ));
    }

    let kind = if body.free_mode {
        "free".to_string()
    } else if let Some(k) = &body.kind {
        k.clone()
    } else if deck_slugs.len() > 1 {
        "multi".to_string()
    } else {
        "single".to_string()
    };

    let state_json = SessionState {
        queue: build.items.clone(),
        answered: 0,
        results: vec![],
        new_used: build.new_used.clone(),
        notes: notes.clone(),
        started_at: now,
        time_limit_ms,
        day_mode: format!("{:?}", day_mode).to_lowercase(),
        undo: None,
    };
    let plan_json = json!({
        "capacity": capacity.capacity,
        "band": capacity.band.key(),
        "band_label": capacity.band.label_it(),
        "review_capacity": capacity.review_capacity,
        "overdue_recovery_cap": capacity.overdue_recovery_cap,
        "budget": budget.decks,
        "day_mode": format!("{:?}", day_mode).to_lowercase(),
        "time_limit_ms": time_limit_ms,
        "new_extra": new_extra,
        "reviews_planned": build.reviews_count,
        "new_planned": build.new_count,
        "early_count": build.early_count,
        "notes": notes,
        "explanations": capacity.explanations,
        "decisions": budget.decisions,
        "free_mode": body.free_mode,
        "include_early": body.include_early,
    });
    let deck_ids: Vec<String> = all_decks
        .iter()
        .filter(|d| deck_slugs.contains(&d.slug))
        .map(|d| d.id.clone())
        .collect();

    let id = uuid::Uuid::new_v4().to_string();
    let row = StudySession {
        id: id.clone(),
        user_id: user_id.clone(),
        kind,
        deck_ids: serde_json::to_string(&deck_ids)?,
        status: "active".to_string(),
        plan: plan_json.to_string(),
        state: serde_json::to_string(&state_json)?,
        started_at: now,
        ended_at: None,
        updated_at: now,
        version: 1,
        device_id: body.device_id.clone(),
    };
    sessions::insert(pool, &row).await?;

    let row = load_session(pool, user_id, &id).await?;
    let mut view = session_view(&row);
    view.resumed = Some(false);
    Ok(view)
}

pub async fn active_session(pool: &Pool, user_id: &str) -> ApiResult<ActiveSessionResponse> {
    let row = sessions::find_active(pool, user_id).await?;
    Ok(ActiveSessionResponse {
        session: row.as_ref().map(session_view),
    })
}

pub async fn answer(
    pool: &Pool,
    user_id: &str,
    id: &str,
    body: &AnswerRequest,
) -> ApiResult<AnswerResponse> {
    let row = load_session(pool, user_id, id).await?;
    if row.status != "active" {
        return Err(ApiError::conflict("La sessione non è attiva"));
    }
    let mut st: SessionState = serde_json::from_str(&row.state).unwrap_or_default();

    // Idempotenza lato sessione: se l'operazione è già stata registrata (es. il
    // client non ha ricevuto la risposta e riprova), restituiamo lo stesso esito
    // senza far avanzare di nuovo la coda.
    if let Some(op_id) = &body.op_id {
        if let Some(h) = review_history::find_by_id_and_user(pool, op_id, user_id).await? {
            let outcome = apply_review(
                pool,
                user_id,
                &crate::dto::review::ReviewInput {
                    op_id: Some(op_id.clone()),
                    card_id: h.card_id.clone(),
                    direction: Some(h.direction.clone()),
                    rating: h.rating as i32,
                    elapsed_ms: h.elapsed_ms,
                    reviewed_at: Some(h.reviewed_at),
                    session_id: Some(row.id.clone()),
                    device_id: body.device_id.clone(),
                    was_early: h.was_early != 0,
                    free_mode: h.free_mode != 0,
                    base_version: None,
                    writing_input: None,
                },
            )
            .await?;
            let view = session_view(&row);
            return Ok(AnswerResponse {
                outcome,
                next: st.queue.first().cloned(),
                finished: st.queue.is_empty(),
                progress: get_progress(pool, user_id, &h.card_id, &h.direction).await?,
                session: AnswerSession::Full(view),
            });
        }
    }

    let current = st
        .queue
        .first()
        .cloned()
        .ok_or_else(|| ApiError::bad_request("La sessione non ha altre carte in coda"))?;
    if current.card_id != body.card_id {
        return Err(ApiError::conflict(
            "La carta risposta non corrisponde alla carta corrente della sessione",
        ));
    }
    let direction_matches = match body.direction.as_deref() {
        Some(d) => d == current.direction,
        None => true,
    };
    if !direction_matches {
        return Err(ApiError::conflict(
            "Direzione di studio non corrispondente alla carta corrente",
        ));
    }

    let progress_before = get_progress(pool, user_id, &current.card_id, &current.direction).await?;
    let queue_before = st.queue.clone();
    let new_used_before = st.new_used.clone();

    let outcome = apply_review(
        pool,
        user_id,
        &body.to_review_input(
            body.op_id.clone(),
            current.card_id.clone(),
            if current.direction == "default" {
                None
            } else {
                Some(current.direction.clone())
            },
            Some(row.id.clone()),
            current.was_early,
            current.free_mode,
            body.writing_input.clone(),
        ),
    )
    .await?;

    // Rimuovi la carta corrente dalla coda.
    st.queue.remove(0);

    // Ripresenta le carte in apprendimento/recupero (se non è uno studio anticipato o libero).
    let in_learning = outcome.state_after == "learning" || outcome.state_after == "relearning";
    if in_learning && !current.free_mode && !current.was_early {
        if let Some(next_item) = requeue_item(&current, 3) {
            st.queue.push(next_item);
        }
    }

    // Known Word Detection: le parole già conosciute non consumano il budget.
    if outcome.budget_refund {
        if let Some(used) = st.new_used.get_mut(&current.deck_slug) {
            *used = used.saturating_sub(1);
        }
    }

    st.undo = Some(UndoSnapshot {
        history_id: outcome.history_id.clone(),
        card_id: current.card_id.clone(),
        direction: current.direction.clone(),
        progress: progress_before,
        version_after: outcome.progress_version,
        queue: queue_before,
        new_used: new_used_before,
    });
    st.answered += 1;
    st.results.push(SessionResultSummary {
        card_id: current.card_id.clone(),
        direction: current.direction.clone(),
        rating: outcome.rating,
        rating_applied: outcome.rating_applied,
        correct: outcome.rating_applied >= 3,
        elapsed_ms: body.elapsed_ms,
        interval_days: outcome.interval_days,
        known_before: outcome.known_word.known_before,
        is_extra: current.is_extra,
        was_early: current.was_early,
    });

    let now = now_ms();
    let finished = st.queue.is_empty();
    let new_status = if finished {
        "completed"
    } else {
        row.status.as_str()
    };
    let new_version = row.version + 1;
    let plan_value: Value = serde_json::from_str(&row.plan).unwrap_or(Value::Null);

    sessions::update_state(
        pool,
        &row.id,
        user_id,
        new_status,
        &serde_json::to_string(&st)?,
        now,
        if finished { Some(now) } else { None },
        new_version,
    )
    .await?;

    let next = st.queue.first().cloned();
    let progress = get_progress(pool, user_id, &current.card_id, &current.direction).await?;

    Ok(AnswerResponse {
        outcome,
        next,
        finished,
        progress,
        session: AnswerSession::Summary(AnswerSessionSummary {
            id: row.id.clone(),
            status: new_status.to_string(),
            remaining: st.queue.len(),
            answered: st.answered,
            plan: plan_value,
            results: st.results.clone(),
            notes: st.notes.clone(),
            started_at: st.started_at,
            time_limit_ms: st.time_limit_ms,
        }),
    })
}

async fn set_status(pool: &Pool, user_id: &str, id: &str, status: &str) -> ApiResult<SessionView> {
    let row = load_session(pool, user_id, id).await?;
    let now = now_ms();
    if status == "completed" || status == "abandoned" {
        // Chiusa la sessione, l'ultima risposta diventa definitiva.
        let mut st: SessionState = serde_json::from_str(&row.state).unwrap_or_default();
        st.undo = None;
        let state = serde_json::to_string(&st)?;
        sessions::update_state(pool, id, user_id, status, &state, now, Some(now), row.version + 1)
            .await?;
    } else {
        sessions::update_status(pool, id, user_id, status, now, None, row.version + 1).await?;
    }
    let row = load_session(pool, user_id, id).await?;
    Ok(session_view(&row))
}

/// Annulla l'ultima risposta della sessione: progressi, storico, tentativo di
/// scrittura e coda tornano come prima, in un'unica transazione.
pub async fn undo(pool: &Pool, user_id: &str, id: &str) -> ApiResult<SessionView> {
    let row = load_session(pool, user_id, id).await?;
    let mut st: SessionState = serde_json::from_str(&row.state).unwrap_or_default();
    let snap = match st.undo.take() {
        Some(s) if row.status != "abandoned" => s,
        _ => return Err(ApiError::conflict("Non c'è nessuna risposta da annullare")),
    };
    let current = get_progress(pool, user_id, &snap.card_id, &snap.direction)
        .await?
        .ok_or_else(|| ApiError::conflict("La carta è stata modificata: non posso annullare"))?;
    if current.version != snap.version_after {
        return Err(ApiError::conflict(
            "La carta è stata ripassata altrove dopo questa risposta: non posso annullare",
        ));
    }

    st.queue = snap.queue;
    st.new_used = snap.new_used;
    st.answered = st.answered.saturating_sub(1);
    st.results.pop();

    let now = now_ms();
    let mut tx = pool.begin().await?;
    match &snap.progress {
        // La versione continua a crescere, così gli altri dispositivi vedono la modifica.
        Some(before) => {
            let mut restored = before.clone();
            restored.version = current.version + 1;
            restored.updated_at = now;
            progress::update_after_review(&mut *tx, &restored).await?;
        }
        None => progress::delete(&mut *tx, &current.id, user_id).await?,
    }
    review_history::delete(&mut *tx, &snap.history_id, user_id).await?;
    writing_attempts::delete(&mut *tx, &snap.history_id, user_id).await?;
    change_log::insert(
        &mut *tx,
        &uuid::Uuid::new_v4().to_string(),
        user_id,
        "card_progress",
        &current.id,
        current.version + 1,
        "review.undo",
        now,
        "",
    )
    .await?;
    sessions::update_state(
        &mut *tx,
        &row.id,
        user_id,
        "active",
        &serde_json::to_string(&st)?,
        now,
        None,
        row.version + 1,
    )
    .await?;
    tx.commit().await?;

    let row = load_session(pool, user_id, id).await?;
    Ok(session_view(&row))
}

pub async fn pause(pool: &Pool, user_id: &str, id: &str) -> ApiResult<SessionView> {
    set_status(pool, user_id, id, "paused").await
}

pub async fn resume(pool: &Pool, user_id: &str, id: &str) -> ApiResult<SessionView> {
    set_status(pool, user_id, id, "active").await
}

pub async fn finish(pool: &Pool, user_id: &str, id: &str) -> ApiResult<SessionView> {
    set_status(pool, user_id, id, "completed").await
}

pub async fn abandon(pool: &Pool, user_id: &str, id: &str) -> ApiResult<SessionView> {
    set_status(pool, user_id, id, "abandoned").await
}
