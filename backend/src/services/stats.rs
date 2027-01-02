//! Statistiche, Learning Capacity, piano giornaliero e budget nuove carte.

use crate::db::{date_from_ms, now_ms, Pool};
use crate::dto::stats::{
    AdaptiveMetricDto, DailyStat, DeckStat, DifficultyBucket, ProgressOverviewResponse,
    RatingsDto, StagesDto, StatsResponse, StatsSummaryDto, StreakDto,
};
use crate::engines::load::{self, BudgetPlan, CapacityInput, CapacityResult, DayMode};
use crate::engines::memory::{display_stage, CardState};
use crate::error::ApiResult;
use crate::models::{Card, CardProgress, NewCardOverrides, ReviewHistory, ScheduledBreak, UserSettings};
use crate::repositories::{breaks, cards, decks, metrics, plans, progress, review_history, users};
use crate::services::deck::compute_deck_summaries;
use crate::services::MATURE_DAYS;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct StatsSummary {
    pub total_reviews: i64,
    pub accuracy: f64,
    pub retention: f64,
    pub avg_response_ms: f64,
    pub avg_stability: f64,
    pub matured_ratio: f64,
    pub active_days_7: u32,
    pub active_days_14: u32,
    pub reviews_today: i64,
    pub time_today_ms: i64,
    pub total_study_time_ms: i64,
    pub reviews_last_7: i64,
    pub new_learned: i64,
    pub known_existing: i64,
    pub due_today: i64,
    pub overdue: i64,
    pub vocabulary_matured: i64,
}

pub async fn compute_stats(pool: &Pool, user_id: &str, now: i64) -> ApiResult<StatsSummary> {
    let since = now - 90 * 86_400_000;
    let history = review_history::list_by_user_since(pool, user_id, since).await?;
    let progress = progress::list_by_user(pool, user_id).await?;

    let day_ms = 86_400_000i64;
    let today_start = now - (now.rem_euclid(day_ms));
    let days_ago = |ms: i64| (now - ms) / day_ms;

    let mut s = StatsSummary::default();
    let total = history.len() as f64;
    if total > 0.0 {
        let correct = history.iter().filter(|h| h.rating >= 3).count() as f64;
        s.accuracy = correct / total;
        let review_phase: Vec<&ReviewHistory> = history
            .iter()
            .filter(|h| h.state_before == "review" || h.state_before == "relearning")
            .collect();
        s.retention = if review_phase.is_empty() {
            s.accuracy
        } else {
            review_phase.iter().filter(|h| h.rating >= 3).count() as f64
                / review_phase.len() as f64
        };
        let with_time: Vec<&ReviewHistory> = history.iter().filter(|h| h.elapsed_ms > 0).collect();
        if !with_time.is_empty() {
            s.avg_response_ms =
                with_time.iter().map(|h| h.elapsed_ms as f64).sum::<f64>() / with_time.len() as f64;
        }
        s.total_study_time_ms = history.iter().map(|h| h.elapsed_ms).sum();
        s.reviews_today = history
            .iter()
            .filter(|h| h.reviewed_at >= today_start)
            .count() as i64;
        s.time_today_ms = history
            .iter()
            .filter(|h| h.reviewed_at >= today_start)
            .map(|h| h.elapsed_ms)
            .sum();
        s.reviews_last_7 = history
            .iter()
            .filter(|h| h.reviewed_at >= now - 7 * day_ms)
            .count() as i64;
        let active7: HashSet<i64> = history
            .iter()
            .filter(|h| h.reviewed_at >= now - 7 * day_ms)
            .map(|h| h.reviewed_at / day_ms)
            .collect();
        let active14: HashSet<i64> = history
            .iter()
            .filter(|h| h.reviewed_at >= now - 14 * day_ms)
            .map(|h| h.reviewed_at / day_ms)
            .collect();
        s.active_days_7 = active7.len() as u32;
        s.active_days_14 = active14.len() as u32;
    }
    s.total_reviews = history.len() as i64;

    let learned: Vec<&CardProgress> = progress
        .iter()
        .filter(|p| p.state != "new" && p.origin != "placement")
        .collect();
    s.new_learned = progress.iter().filter(|p| p.origin == "learned").count() as i64;
    s.known_existing = progress.iter().filter(|p| p.origin == "existing").count() as i64;
    if !learned.is_empty() {
        s.avg_stability = learned.iter().map(|p| p.stability).sum::<f64>() / learned.len() as f64;
        let matured = learned.iter().filter(|p| p.stability >= MATURE_DAYS).count() as f64;
        s.matured_ratio = matured / learned.len() as f64;
        s.vocabulary_matured = progress
            .iter()
            .filter(|p| p.stability >= MATURE_DAYS && p.origin != "placement")
            .count() as i64;
    }
    for p in &progress {
        if p.state == "new" {
            continue;
        }
        if let Some(due) = p.due_at {
            if due <= now {
                s.due_today += 1;
                if due < today_start {
                    s.overdue += 1;
                }
            }
        }
    }
    let _ = days_ago;
    Ok(s)
}

/// Giorno di calendario (YYYY-MM-DD) in cui cade `now`.
pub fn day_string(now: i64) -> String {
    date_from_ms(now)
}

/// Nuove carte giornaliere dei soli mazzi aperti: un mazzo bloccato non deve
/// comparire nel piano né nel carico stimato.
async fn open_deck_budgets(
    pool: &Pool,
    user_id: &str,
    settings: &UserSettings,
    now: i64,
) -> ApiResult<NewCardOverrides> {
    let level = users::find_by_id(pool, user_id)
        .await?
        .map(|u| u.onboarding_level)
        .unwrap_or_default();
    let mut budgets = settings.new_cards_per_day.clone();
    for deck in compute_deck_summaries(pool, user_id, settings, &level, now).await? {
        if deck.unlocked {
            continue;
        }
        match deck.slug.as_str() {
            "hiragana" => budgets.hiragana = 0,
            "katakana" => budgets.katakana = 0,
            "vocabolario" => budgets.vocabolario = 0,
            "grammatica" => budgets.grammatica = 0,
            _ => {}
        }
    }
    Ok(budgets)
}

/// Piano giornaliero corrente e CapacityResult.
pub async fn compute_plan_for_today(
    pool: &Pool,
    user_id: &str,
    settings: &UserSettings,
    now: i64,
) -> ApiResult<(CapacityResult, BudgetPlan, DayMode)> {
    let stats = compute_stats(pool, user_id, now).await?;
    let today = day_string(now);
    let breaks = breaks::list_active_on(pool, user_id, &today).await?;

    let day_mode = if breaks
        .iter()
        .any(|b| b.kind == "pause" || b.kind == "recupero_graduale" || b.kind == "recovery")
    {
        DayMode::Pause
    } else if breaks
        .iter()
        .any(|b| b.kind == "light_day" || b.kind == "giornata_leggera")
    {
        DayMode::Light
    } else if breaks
        .iter()
        .any(|b| b.kind == "intensive" || b.kind == "intensiva")
    {
        DayMode::Intensive
    } else {
        match settings.session_mode.as_str() {
            "light" => DayMode::Light,
            "intensive" => DayMode::Intensive,
            _ => DayMode::Standard,
        }
    };

    let base_budgets = open_deck_budgets(pool, user_id, settings, now).await?;
    let base_total = base_budgets.hiragana
        + base_budgets.katakana
        + base_budgets.vocabolario
        + base_budgets.grammatica;

    let capacity_input = CapacityInput {
        accuracy: stats.accuracy,
        retention: stats.retention,
        avg_response_ms: stats.avg_response_ms.max(2500.0),
        due_today: stats.due_today.max(0) as u32,
        overdue: stats.overdue.max(0) as u32,
        new_planned: base_total,
        daily_minutes: settings.daily_minutes,
        active_days_last_7: stats.active_days_7,
        active_days_last_14: stats.active_days_14,
        total_reviews: stats.total_reviews.max(0) as u64,
        avg_stability_days: stats.avg_stability,
        matured_ratio: stats.matured_ratio,
    };
    let capacity = load::compute_capacity(&capacity_input);

    // Storico capacity (per la gradualità dell'aumento).
    let recent_capacities = metrics::recent_capacities(pool, user_id, 7).await?;
    let budget = load::compute_budget(&base_budgets, capacity.capacity, &recent_capacities, day_mode);

    // Salva/aggiorna adaptive_metrics e daily_plans per oggi.
    let now_ts = now_ms();
    let metrics_json = serde_json::json!({
        "accuracy_score": capacity.accuracy_score,
        "speed_score": capacity.speed_score,
        "retention_score": capacity.retention_score,
        "workload_score": capacity.workload_score,
        "consistency_score": capacity.consistency_score,
        "review_capacity": capacity.review_capacity,
        "pressure": capacity.pressure,
        "overdue_recovery_cap": capacity.overdue_recovery_cap,
    });
    if let Some(id) = metrics::find_id(pool, user_id, &today).await? {
        metrics::update(
            pool,
            &id,
            capacity.capacity,
            stats.accuracy,
            stats.avg_response_ms as i64,
            stats.retention,
            capacity.workload_score,
            capacity.consistency_score,
            &metrics_json.to_string(),
            now_ts,
        )
        .await?;
    } else {
        metrics::insert(
            pool,
            &uuid::Uuid::new_v4().to_string(),
            user_id,
            &today,
            capacity.capacity,
            stats.accuracy,
            stats.avg_response_ms as i64,
            stats.retention,
            capacity.workload_score,
            capacity.consistency_score,
            &metrics_json.to_string(),
            now_ts,
        )
        .await?;
    }

    let new_budget_json: HashMap<String, u32> = budget
        .decks
        .iter()
        .map(|d| (d.slug.clone(), d.budget))
        .collect();
    let decisions_json = serde_json::to_string(&budget.decisions)?;
    if let Some(id) = plans::find_id(pool, user_id, &today).await? {
        plans::update(
            pool,
            &id,
            &serde_json::to_string(&new_budget_json)?,
            stats.due_today + stats.overdue,
            capacity.capacity,
            &decisions_json,
            now_ts,
        )
        .await?;
    } else {
        plans::insert(
            pool,
            &uuid::Uuid::new_v4().to_string(),
            user_id,
            &today,
            &serde_json::to_string(&new_budget_json)?,
            stats.due_today + stats.overdue,
            capacity.capacity,
            &decisions_json,
            now_ts,
            now_ts,
        )
        .await?;
    }

    Ok((capacity, budget, day_mode))
}

/// Nuove carte già usate oggi per mazzo (slug -> conteggio).
pub async fn new_used_today(
    pool: &Pool,
    user_id: &str,
    now: i64,
) -> ApiResult<HashMap<String, u32>> {
    let day_ms = 86_400_000i64;
    let start = now - now.rem_euclid(day_ms);
    let end = start + day_ms;
    let rows = review_history::new_used_by_deck(pool, user_id, start, end).await?;
    let decks = decks::list(pool).await?;
    let id_to_slug: HashMap<String, String> =
        decks.iter().map(|d| (d.id.clone(), d.slug.clone())).collect();
    let mut out = HashMap::new();
    for (deck_id, count) in rows {
        if let Some(slug) = id_to_slug.get(&deck_id) {
            out.insert(slug.clone(), count.max(0) as u32);
        }
    }
    Ok(out)
}

async fn metrics_last_days(
    pool: &Pool,
    user_id: &str,
    days: i64,
) -> ApiResult<Vec<AdaptiveMetricDto>> {
    let since = date_from_ms(now_ms() - days * 86_400_000);
    let rows = metrics::list_since(pool, user_id, &since).await?;
    Ok(rows
        .into_iter()
        .map(|m| AdaptiveMetricDto {
            date: m.date,
            capacity: m.capacity,
            accuracy: m.accuracy,
            avg_response_ms: m.avg_response_ms,
            retention: m.retention,
            workload: m.workload,
            consistency: m.consistency,
        })
        .collect())
}

/// Costruisce la risposta completa di `GET /api/stats`.
pub async fn stats_report(pool: &Pool, user_id: &str, now: i64) -> ApiResult<StatsResponse> {
    let settings = crate::services::settings::get_settings(pool, user_id).await?;
    let s = compute_stats(pool, user_id, now).await?;
    let (capacity, _budget, _mode) = compute_plan_for_today(pool, user_id, &settings, now).await?;

    let day_ms = 86_400_000i64;
    let since = now - 30 * day_ms;
    let history = review_history::list_by_user_since(pool, user_id, since).await?;
    let progress = progress::list_by_user(pool, user_id).await?;
    let all_decks = decks::list(pool).await?;
    let all_cards = cards::list_all(pool).await?;
    let card_map: HashMap<&str, &Card> = all_cards.iter().map(|c| (c.id.as_str(), c)).collect();
    let deck_slug_by_id: HashMap<&str, &str> = all_decks
        .iter()
        .map(|d| (d.id.as_str(), d.slug.as_str()))
        .collect();

    // Serie giornaliera (ultimi 30 giorni, inclusi i giorni vuoti).
    let today_start = now - now.rem_euclid(day_ms);
    let mut daily_map: HashMap<String, (i64, i64, i64, i64)> = HashMap::new(); // reviews, correct, time, new_learned
    let mut rating_counts: HashMap<i64, i64> = HashMap::new();
    for h in &history {
        let date = date_from_ms(h.reviewed_at);
        let e = daily_map.entry(date).or_insert((0, 0, 0, 0));
        e.0 += 1;
        if h.rating >= 3 {
            e.1 += 1;
            if h.state_before == "new" {
                e.3 += 1;
            }
        }
        e.2 += h.elapsed_ms;
        *rating_counts.entry(h.rating).or_insert(0) += 1;
    }
    let mut daily = Vec::new();
    for offset in (0..30).rev() {
        let ds = date_from_ms(today_start - offset * day_ms);
        let (reviews, correct, time_ms, new_learned) =
            daily_map.get(&ds).copied().unwrap_or((0, 0, 0, 0));
        daily.push(DailyStat {
            date: ds,
            reviews,
            correct,
            accuracy: if reviews > 0 {
                correct as f64 / reviews as f64
            } else {
                0.0
            },
            time_ms,
            new_learned,
        });
    }

    // Costanza: streak e frequenza settimanale (su tutto lo storico, ultimo anno).
    let recent_times = review_history::distinct_review_days(pool, user_id, now - 365 * day_ms).await?;
    let mut days_set: HashSet<i64> = recent_times.into_iter().collect();
    let today_day = now / day_ms;
    // La streak considera oggi o ieri come giorno di riferimento (la giornata non è finita).
    let mut streak = 0i64;
    let mut cursor = if days_set.contains(&today_day) {
        today_day
    } else if days_set.contains(&(today_day - 1)) {
        today_day - 1
    } else {
        today_day + 1
    };
    while days_set.contains(&cursor) {
        streak += 1;
        cursor -= 1;
    }
    let mut longest = 0i64;
    let mut sorted_days: Vec<i64> = days_set.drain().collect();
    sorted_days.sort();
    let mut run = 0i64;
    let mut prev: Option<i64> = None;
    for d in sorted_days {
        run = if prev.map(|p| d == p + 1).unwrap_or(false) {
            run + 1
        } else {
            1
        };
        longest = longest.max(run);
        prev = Some(d);
    }

    // Distribuzione per stato e stabilità.
    let mut stage_counts: HashMap<&str, i64> = HashMap::new();
    let mut deck_map: HashMap<String, DeckStat> = HashMap::new();
    let mut stability_values: Vec<f64> = Vec::new();
    for p in &progress {
        let state = CardState::from_str(&p.state);
        let stage = display_stage(state, p.stability);
        *stage_counts.entry(stage).or_insert(0) += 1;
        stability_values.push(p.stability);
        let Some(card) = card_map.get(p.card_id.as_str()) else {
            continue;
        };
        let slug = deck_slug_by_id
            .get(card.deck_id.as_str())
            .copied()
            .unwrap_or("")
            .to_string();
        let entry = deck_map.entry(slug.clone()).or_insert_with(|| DeckStat {
            slug: slug.clone(),
            total: 0,
            new: 0,
            learning: 0,
            review: 0,
            relearning: 0,
            mature: 0,
            learned_new: 0,
            known_existing: 0,
            placement: 0,
        });
        entry.total += 1;
        match p.state.as_str() {
            "new" => entry.new += 1,
            "learning" => entry.learning += 1,
            "review" => entry.review += 1,
            "relearning" => entry.relearning += 1,
            _ => {}
        }
        if stage == "mature" {
            entry.mature += 1;
        }
        match p.origin.as_str() {
            "learned" if p.state != "new" && p.review_count > 0 => entry.learned_new += 1,
            "existing" if p.state != "new" => entry.known_existing += 1,
            "placement" if p.state != "new" => entry.placement += 1,
            _ => {}
        }
    }
    let mut difficulty_histogram = [0i64; 5];
    for p in &progress {
        let d = p.difficulty;
        if p.state != "new" && d > 0.0 {
            let idx = ((d.ceil() as usize).clamp(1, 5)) - 1;
            difficulty_histogram[idx] += 1;
        }
    }
    stability_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_stability = if stability_values.is_empty() {
        0.0
    } else {
        stability_values[stability_values.len() / 2]
    };

    Ok(StatsResponse {
        capacity: capacity.clone(),
        summary: StatsSummaryDto {
            total_reviews: s.total_reviews,
            accuracy: s.accuracy,
            retention: s.retention,
            avg_response_ms: s.avg_response_ms,
            avg_stability: s.avg_stability,
            median_stability,
            matured_ratio: s.matured_ratio,
            reviews_today: s.reviews_today,
            time_today_ms: s.time_today_ms,
            total_study_time_ms: s.total_study_time_ms,
            new_learned: s.new_learned,
            known_existing: s.known_existing,
            due_today: s.due_today,
            overdue: s.overdue,
            vocabulary_matured: s.vocabulary_matured,
        },
        streak: StreakDto {
            current: streak,
            longest,
            active_days_7: s.active_days_7,
            active_days_14: s.active_days_14,
            weekly_frequency: s.active_days_7 as f64 / 7.0,
            consistency_score: capacity.consistency_score,
            note: "La costanza è misurata su frequenza settimanale, tempo di studio, ripetizioni completate e regolarità, non solo sulla streak giornaliera.".to_string(),
        },
        daily,
        decks: deck_map,
        stages: StagesDto {
            new: stage_counts.get("new").copied().unwrap_or(0),
            learning: stage_counts.get("learning").copied().unwrap_or(0),
            consolidating: stage_counts.get("consolidating").copied().unwrap_or(0),
            mature: stage_counts.get("mature").copied().unwrap_or(0),
            relearning: stage_counts.get("relearning").copied().unwrap_or(0),
        },
        ratings: RatingsDto {
            again: rating_counts.get(&1).copied().unwrap_or(0),
            hard: rating_counts.get(&2).copied().unwrap_or(0),
            good: rating_counts.get(&3).copied().unwrap_or(0),
            easy: rating_counts.get(&4).copied().unwrap_or(0),
        },
        difficulty_distribution: vec![
            DifficultyBucket { label: "1 (molto facile)".into(), count: difficulty_histogram[0] },
            DifficultyBucket { label: "2 (facile)".into(), count: difficulty_histogram[1] },
            DifficultyBucket { label: "3 (media)".into(), count: difficulty_histogram[2] },
            DifficultyBucket { label: "4 (difficile)".into(), count: difficulty_histogram[3] },
            DifficultyBucket { label: "5 (molto difficile)".into(), count: difficulty_histogram[4] },
        ],
        adaptive_metrics: metrics_last_days(pool, user_id, 14).await?,
    })
}

/// Vista orientata ai progressi di `GET /api/progress`.
pub async fn progress_overview(
    pool: &Pool,
    user_id: &str,
    now: i64,
) -> ApiResult<ProgressOverviewResponse> {
    let stats = stats_report(pool, user_id, now).await?;
    Ok(ProgressOverviewResponse {
        daily: stats.daily,
        decks: stats.decks,
        stages: stats.stages,
        streak: stats.streak,
        summary: stats.summary,
        capacity: stats.capacity,
    })
}

/// Piano di studio su più giorni (`GET /api/plan`).
pub async fn plan_report(
    pool: &Pool,
    user_id: &str,
    requested_days: u32,
    now: i64,
) -> ApiResult<crate::dto::plan::PlanResponse> {
    let settings = crate::services::settings::get_settings(pool, user_id).await?;
    let (capacity, budget, _today_mode) =
        compute_plan_for_today(pool, user_id, &settings, now).await?;
    let days = requested_days.clamp(1, 30);
    let progress = progress::list_by_user(pool, user_id).await?;
    let all_breaks = breaks::list_by_user(pool, user_id).await?;
    let stats = compute_stats(pool, user_id, now).await?;
    let avg_ms = if stats.avg_response_ms > 0.0 {
        stats.avg_response_ms
    } else {
        6000.0
    };

    let today = chrono::Utc::now().date_naive();
    let base_budgets = open_deck_budgets(pool, user_id, &settings, now).await?;
    let mut day_list = Vec::new();
    for offset in 0..days {
        let date = today + chrono::Duration::days(offset as i64);
        let date_s = date.format("%Y-%m-%d").to_string();
        let start_ms = date.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis();
        let end_ms = start_ms + 86_400_000;
        let day_breaks: Vec<&ScheduledBreak> = all_breaks
            .iter()
            .filter(|b| b.starts_on.as_str() <= date_s.as_str() && b.ends_on.as_str() >= date_s.as_str())
            .collect();
        let mode = if day_breaks
            .iter()
            .any(|b| b.kind == "pause" || b.kind == "recovery")
        {
            "pause"
        } else if day_breaks.iter().any(|b| b.kind == "light_day") {
            "light"
        } else if day_breaks.iter().any(|b| b.kind == "intensive") {
            "intensive"
        } else {
            "standard"
        };
        let new_budget: HashMap<String, u32> = if offset == 0 {
            budget
                .decks
                .iter()
                .map(|d| (d.slug.clone(), d.budget))
                .collect()
        } else {
            let dm = match mode {
                "pause" => load::DayMode::Pause,
                "light" => load::DayMode::Light,
                "intensive" => load::DayMode::Intensive,
                _ => load::DayMode::Standard,
            };
            let b = load::compute_budget(
                &base_budgets,
                capacity.capacity,
                &[],
                dm,
            );
            b.decks
                .iter()
                .map(|d| (d.slug.clone(), d.budget))
                .collect()
        };
        let reviews_estimated = progress
            .iter()
            .filter(|p| p.state != "new")
            .filter(|p| p.due_at.map(|d| d <= end_ms).unwrap_or(false))
            .filter(|p| offset == 0 || p.due_at.map(|d| d > start_ms).unwrap_or(false))
            .count();
        let new_total: u32 = new_budget.values().sum();
        let load_minutes = ((reviews_estimated as f64 * avg_ms
            + (new_total as f64) * (avg_ms + 4000.0))
            / 60_000.0)
            .round();
        day_list.push(crate::dto::plan::PlanDay {
            date: date_s,
            weekday: date.format("%A").to_string(),
            day_mode: mode.to_string(),
            breaking: !day_breaks.is_empty(),
            new_budget,
            reviews_estimated,
            load_minutes,
            suggested_light_day: load::suggest_light_day(stats.active_days_7, 0).is_some()
                && offset == 2,
        });
    }

    let explanations = capacity.explanations.clone();
    let decisions = budget.decisions.clone();
    Ok(crate::dto::plan::PlanResponse {
        date: date_from_ms(now),
        band_label: capacity.band.label_it().to_string(),
        capacity,
        days: day_list,
        decisions,
        explanations,
        day_mode: format!("{:?}", budget.day_mode).to_lowercase(),
        reviews_due: stats.due_today,
        overdue: stats.overdue,
        budget,
    })
}
