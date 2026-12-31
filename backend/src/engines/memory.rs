//! Memory Engine — pianificazione SRS basata su FSRS (Free Spaced Repetition Scheduler).
//!
//! Implementazione deterministica delle formule FSRS-4.5 con 17 parametri
//! addestrabili. Lo stato di ogni carta (stabilità, difficoltà) evolve in base
//! alle valutazioni Again/Hard/Good/Easy e al tempo trascorso.
//!
//! Stati: `new` (nuova), `learning` (in apprendimento), `review` (in consolidamento
//! o matura se stabilità ≥ 21 giorni), `relearning` (da recuperare).

use serde::{Deserialize, Serialize};

pub const DAY_MS: i64 = 24 * 60 * 60 * 1000;
pub const MINUTE_MS: i64 = 60 * 1000;

pub const AGAIN: i32 = 1;
pub const HARD: i32 = 2;
pub const GOOD: i32 = 3;
pub const EASY: i32 = 4;

/// Soglia (in giorni di stabilità) oltre la quale una carta è considerata matura.
pub const MATURE_STABILITY_DAYS: f64 = 21.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardState {
    New,
    Learning,
    Review,
    Relearning,
}

impl CardState {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardState::New => "new",
            CardState::Learning => "learning",
            CardState::Review => "review",
            CardState::Relearning => "relearning",
        }
    }
    pub fn from_str(s: &str) -> Self {
        match s {
            "learning" => CardState::Learning,
            "review" => CardState::Review,
            "relearning" => CardState::Relearning,
            _ => CardState::New,
        }
    }
}

/// Stato di memoria di una carta (derivato da `card_progress`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryState {
    pub state: CardState,
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i64,
    pub lapses: i64,
    pub last_review_at: Option<i64>,
    pub scheduled_days: f64,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            state: CardState::New,
            stability: 0.0,
            difficulty: 0.0,
            reps: 0,
            lapses: 0,
            last_review_at: None,
            scheduled_days: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FsrsParams {
    /// Parametri FSRS-4.5 di default.
    pub weights: [f64; 17],
    /// Ritenzione desiderata (0.7–0.97).
    pub desired_retention: f64,
    pub maximum_interval_days: f64,
    /// Passi di apprendimento in minuti (Again, Hard).
    pub learning_steps_minutes: [f64; 2],
    /// Passo di recupero in minuti.
    pub relearning_step_minutes: f64,
}

impl Default for FsrsParams {
    fn default() -> Self {
        Self {
            weights: [
                0.4872, 1.4003, 3.7145, 13.8206, 5.1618, 1.2298, 0.8975, 0.031, 1.6474, 0.1367,
                1.0461, 2.1072, 0.0793, 0.3246, 1.587, 0.2272, 2.8755,
            ],
            desired_retention: 0.9,
            maximum_interval_days: 36500.0,
            learning_steps_minutes: [1.0, 10.0],
            relearning_step_minutes: 10.0,
        }
    }
}

impl FsrsParams {
    pub fn with_retention(mut self, retention: f64) -> Self {
        self.desired_retention = retention.clamp(0.7, 0.97);
        self
    }

    fn decay(&self) -> f64 {
        -0.5
    }
    fn factor(&self) -> f64 {
        self.desired_retention.powf(1.0 / self.decay()) - 1.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleResult {
    pub state: CardState,
    pub state_before: CardState,
    pub due_at: i64,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: f64,
    pub scheduled_days: f64,
    pub reps: i64,
    pub lapses: i64,
    /// Probabilità stimata di ricordo al momento della revisione (None per carte nuove).
    pub retrievability: Option<f64>,
    /// Intervallo pianificato in giorni.
    pub interval_days: f64,
}

/// Stabilità iniziale S0(G) = w[G-1].
pub fn init_stability(params: &FsrsParams, rating: i32) -> f64 {
    let idx = (rating.clamp(1, 4) - 1) as usize;
    params.weights[idx].max(0.1)
}

/// Difficoltà iniziale D0(G) = w4 - exp(w5 * (G - 1)) + 1, limitata a [1, 10].
pub fn init_difficulty(params: &FsrsParams, rating: i32) -> f64 {
    let w = &params.weights;
    let d = w[4] - ((w[5] * (rating.clamp(1, 4) - 1) as f64).exp()) + 1.0;
    d.clamp(1.0, 10.0)
}

/// Probabilità di ricordo dopo `elapsed_days` giorni: R(t, S) = (1 + F·t/S)^(-0.5).
pub fn retrievability(params: &FsrsParams, elapsed_days: f64, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    let t = elapsed_days.max(0.0);
    (1.0 + params.factor() * t / stability)
        .powf(params.decay())
        .clamp(0.0, 1.0)
}

/// Intervallo (giorni) per raggiungere la ritenzione desiderata data la stabilità.
pub fn interval_for_stability(params: &FsrsParams, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 1.0;
    }
    let raw = stability / params.factor() * (params.desired_retention.powf(1.0 / params.decay()) - 1.0);
    raw.clamp(1.0, params.maximum_interval_days)
}

/// Nuova difficoltà dopo una valutazione (con ritorno alla media D0(Easy)).
pub fn next_difficulty(params: &FsrsParams, difficulty: f64, rating: i32) -> f64 {
    let w = &params.weights;
    let d = difficulty.clamp(1.0, 10.0);
    let delta = -w[6] * (rating.clamp(1, 4) as f64 - 3.0);
    let d0_easy = init_difficulty(params, EASY);
    let next = w[7] * d0_easy + (1.0 - w[7]) * (d + delta);
    next.clamp(1.0, 10.0)
}

/// Nuova stabilità dopo una revisione riuscita (Hard, Good, Easy).
pub fn next_stability_review(
    params: &FsrsParams,
    difficulty: f64,
    stability: f64,
    retrievability: f64,
    rating: i32,
) -> f64 {
    let w = &params.weights;
    let hard_penalty = if rating == HARD { w[15] } else { 1.0 };
    let easy_bonus = if rating == EASY { w[16] } else { 1.0 };
    let r = retrievability.clamp(0.0, 1.0);
    let growth = w[8].exp()
        * (11.0 - difficulty.clamp(1.0, 10.0))
        * stability.clamp(0.1, 36500.0).powf(-w[9])
        * ((w[10] * (1.0 - r)).exp() - 1.0)
        * hard_penalty
        * easy_bonus;
    (stability * (1.0 + growth)).clamp(0.1, params.maximum_interval_days)
}

/// Nuova stabilità dopo un errore (Again su carta in review). Non supera la
/// stabilità precedente.
pub fn next_stability_fail(
    params: &FsrsParams,
    difficulty: f64,
    stability: f64,
    retrievability: f64,
) -> f64 {
    let w = &params.weights;
    let r = retrievability.clamp(0.0, 1.0);
    let s = w[11]
        * difficulty.clamp(1.0, 10.0).powf(-w[12])
        * ((stability.max(0.1) + 1.0).powf(w[13]) - 1.0)
        * ((w[14] * (1.0 - r)).exp());
    s.clamp(0.1, params.maximum_interval_days).min(stability.max(0.1))
}

/// Classifica lo stato mostrato all'utente (include la fascia "matura").
pub fn display_stage(state: CardState, stability: f64) -> &'static str {
    match state {
        CardState::New => "new",
        CardState::Learning => "learning",
        CardState::Review => {
            if stability >= MATURE_STABILITY_DAYS {
                "mature"
            } else {
                "consolidating"
            }
        }
        CardState::Relearning => "relearning",
    }
}

/// Pianifica la prossima revisione.
///
/// `now_ms` è il momento della risposta; `elapsedms` non influenza la memoria ma
/// viene registrato a parte.
pub fn schedule(
    params: &FsrsParams,
    mem: &MemoryState,
    rating: i32,
    now_ms: i64,
) -> ScheduleResult {
    let rating = rating.clamp(1, 4);
    let state_before = mem.state;
    let elapsed_days = mem
        .last_review_at
        .map(|t| ((now_ms - t).max(0) as f64) / DAY_MS as f64)
        .unwrap_or(0.0);
    let elapsed_days = elapsed_days.max(0.0);

    let r = if mem.stability > 0.0 && mem.last_review_at.is_some() {
        Some(retrievability(params, elapsed_days, mem.stability))
    } else {
        None
    };

    let mut reps = mem.reps + 1;
    let mut lapses = mem.lapses;

    match state_before {
        CardState::New => {
            let stability = init_stability(params, rating);
            let difficulty = init_difficulty(params, rating);
            match rating {
                AGAIN => {
                    let due = now_ms + (params.learning_steps_minutes[0] * MINUTE_MS as f64) as i64;
                    let days = params.learning_steps_minutes[0] / 1440.0;
                    ScheduleResult {
                        state: CardState::Learning,
                        state_before,
                        due_at: due,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: days,
                        reps,
                        lapses,
                        retrievability: None,
                        interval_days: days,
                    }
                }
                HARD => {
                    // Hard su carta nuova: resta in apprendimento con passo intermedio.
                    let step = step_hard_minutes(params);
                    let due = now_ms + (step * MINUTE_MS as f64) as i64;
                    ScheduleResult {
                        state: CardState::Learning,
                        state_before,
                        due_at: due,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: step / 1440.0,
                        reps,
                        lapses,
                        retrievability: None,
                        interval_days: step / 1440.0,
                    }
                }
                _ => {
                    let interval = interval_for_stability(params, stability);
                    ScheduleResult {
                        state: CardState::Review,
                        state_before,
                        due_at: now_ms + (interval * DAY_MS as f64) as i64,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: interval,
                        reps,
                        lapses,
                        retrievability: None,
                        interval_days: interval,
                    }
                }
            }
        }
        CardState::Learning => {
            let mut stability = mem.stability.max(init_stability(params, AGAIN));
            let difficulty = if mem.difficulty > 0.0 {
                next_difficulty(params, mem.difficulty, rating)
            } else {
                init_difficulty(params, rating)
            };
            match rating {
                AGAIN => {
                    stability = init_stability(params, AGAIN).max(stability * 0.5);
                    let step = params.learning_steps_minutes[0];
                    let due = now_ms + (step * MINUTE_MS as f64) as i64;
                    ScheduleResult {
                        state: CardState::Learning,
                        state_before,
                        due_at: due,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: step / 1440.0,
                        reps,
                        lapses,
                        retrievability: r,
                        interval_days: step / 1440.0,
                    }
                }
                HARD => {
                    stability = (stability * 1.1).min(params.maximum_interval_days);
                    let step = step_hard_minutes(params);
                    let due = now_ms + (step * MINUTE_MS as f64) as i64;
                    ScheduleResult {
                        state: CardState::Learning,
                        state_before,
                        due_at: due,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: step / 1440.0,
                        reps,
                        lapses,
                        retrievability: r,
                        interval_days: step / 1440.0,
                    }
                }
                GOOD | EASY => {
                    // Passaggio a review: usa la stabilità iniziale del voto se la
                    // carta è stata vista solo una volta.
                    let base = if mem.reps <= 1 {
                        init_stability(params, rating)
                    } else {
                        stability * if rating == EASY { 2.0 } else { 1.4 }
                    };
                    stability = (stability.max(base)).clamp(0.1, params.maximum_interval_days);
                    let interval = interval_for_stability(params, stability);
                    ScheduleResult {
                        state: CardState::Review,
                        state_before,
                        due_at: now_ms + (interval * DAY_MS as f64) as i64,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: interval,
                        reps,
                        lapses,
                        retrievability: r,
                        interval_days: interval,
                    }
                }
                _ => unreachable!(),
            }
        }
        CardState::Review => {
            let difficulty = next_difficulty(params, mem.difficulty, rating);
            let r_val = r.unwrap_or_else(|| retrievability(params, elapsed_days, mem.stability));
            match rating {
                AGAIN => {
                    let stability = next_stability_fail(params, mem.difficulty, mem.stability, r_val);
                    lapses += 1;
                    let step = params.relearning_step_minutes;
                    let due = now_ms + (step * MINUTE_MS as f64) as i64;
                    ScheduleResult {
                        state: CardState::Relearning,
                        state_before,
                        due_at: due,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: step / 1440.0,
                        reps,
                        lapses,
                        retrievability: Some(r_val),
                        interval_days: step / 1440.0,
                    }
                }
                _ => {
                    let stability =
                        next_stability_review(params, mem.difficulty, mem.stability, r_val, rating);
                    let interval = interval_for_stability(params, stability);
                    ScheduleResult {
                        state: CardState::Review,
                        state_before,
                        due_at: now_ms + (interval * DAY_MS as f64) as i64,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: interval,
                        reps,
                        lapses,
                        retrievability: Some(r_val),
                        interval_days: interval,
                    }
                }
            }
        }
        CardState::Relearning => {
            let difficulty = next_difficulty(params, mem.difficulty, rating);
            let r_val = r.unwrap_or(0.0);
            match rating {
                AGAIN => {
                    let step = params.relearning_step_minutes;
                    let due = now_ms + (step * MINUTE_MS as f64) as i64;
                    ScheduleResult {
                        state: CardState::Relearning,
                        state_before,
                        due_at: due,
                        stability: mem.stability.max(init_stability(params, AGAIN)),
                        difficulty,
                        elapsed_days,
                        scheduled_days: step / 1440.0,
                        reps,
                        lapses,
                        retrievability: r,
                        interval_days: step / 1440.0,
                    }
                }
                _ => {
                    let base = mem.stability.max(init_stability(params, AGAIN));
                    let stability = if base > 0.2 {
                        next_stability_review(params, mem.difficulty, base, r_val.max(0.5), rating)
                    } else {
                        init_stability(params, rating)
                    };
                    let interval = interval_for_stability(params, stability);
                    ScheduleResult {
                        state: CardState::Review,
                        state_before,
                        due_at: now_ms + (interval * DAY_MS as f64) as i64,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days: interval,
                        reps,
                        lapses,
                        retrievability: r,
                        interval_days: interval,
                    }
                }
            }
        }
    }
}

fn step_hard_minutes(params: &FsrsParams) -> f64 {
    params.learning_steps_minutes[1].max(5.0)
}

/// Valutazione consigliata a partire dalla correttezza di una risposta.
pub fn rating_from_answer(correct: bool, fast: bool) -> i32 {
    match (correct, fast) {
        (false, _) => AGAIN,
        (true, true) => EASY,
        (true, false) => GOOD,
    }
}

/// Normalizza gli input di valutazione (1-4).
pub fn validate_rating(rating: i32) -> Option<i32> {
    if (1..=4).contains(&rating) {
        Some(rating)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> FsrsParams {
        FsrsParams::default()
    }

    #[test]
    fn new_card_good_graduates_to_review() {
        let p = params();
        let res = schedule(&p, &MemoryState::default(), GOOD, 1_000_000);
        assert_eq!(res.state, CardState::Review);
        assert!(res.stability > 3.0 && res.stability < 4.0);
        assert!(res.interval_days >= 3.0);
        assert_eq!(res.reps, 1);
        assert_eq!(res.due_at, 1_000_000 + (res.interval_days * DAY_MS as f64) as i64);
    }

    #[test]
    fn new_card_again_stays_learning_with_short_step() {
        let p = params();
        let res = schedule(&p, &MemoryState::default(), AGAIN, 0);
        assert_eq!(res.state, CardState::Learning);
        assert_eq!(res.due_at, 60_000);
    }

    #[test]
    fn new_card_easy_has_longer_interval_than_good() {
        let p = params();
        let good = schedule(&p, &MemoryState::default(), GOOD, 0);
        let easy = schedule(&p, &MemoryState::default(), EASY, 0);
        assert!(easy.interval_days > good.interval_days);
    }

    #[test]
    fn retrievability_is_ninety_percent_at_stability_days() {
        let p = params();
        let r = retrievability(&p, 10.0, 10.0);
        assert!((r - 0.9).abs() < 1e-9, "r={r}");
    }

    #[test]
    fn review_success_increases_stability() {
        let p = params();
        let mem = MemoryState {
            state: CardState::Review,
            stability: 10.0,
            difficulty: 5.0,
            reps: 3,
            lapses: 0,
            last_review_at: Some(0),
            scheduled_days: 10.0,
        };
        let res = schedule(&p, &mem, GOOD, 10 * DAY_MS);
        assert_eq!(res.state, CardState::Review);
        assert!(res.stability > 10.0);
        assert!(res.interval_days > 10.0);
    }

    #[test]
    fn review_failure_decreases_stability_and_counts_lapse() {
        let p = params();
        let mem = MemoryState {
            state: CardState::Review,
            stability: 20.0,
            difficulty: 5.0,
            reps: 4,
            lapses: 0,
            last_review_at: Some(0),
            scheduled_days: 20.0,
        };
        let res = schedule(&p, &mem, AGAIN, 20 * DAY_MS);
        assert_eq!(res.state, CardState::Relearning);
        assert!(res.stability < 20.0);
        assert_eq!(res.lapses, 1);
        assert_eq!(res.reps, 5);
    }

    #[test]
    fn ease_bonus_and_hard_penalty_affect_next_stability() {
        let p = params();
        let s = 15.0;
        let d = 5.0;
        let r = 0.9;
        let hard = next_stability_review(&p, d, s, r, HARD);
        let good = next_stability_review(&p, d, s, r, GOOD);
        let easy = next_stability_review(&p, d, s, r, EASY);
        assert!(hard < good && good < easy);
    }

    #[test]
    fn difficulty_stays_in_range() {
        let p = params();
        let mut d = init_difficulty(&p, GOOD);
        for _ in 0..50 {
            d = next_difficulty(&p, d, AGAIN);
            assert!((1.0..=10.0).contains(&d));
        }
        let mut d = init_difficulty(&p, GOOD);
        for _ in 0..50 {
            d = next_difficulty(&p, d, EASY);
            assert!((1.0..=10.0).contains(&d));
        }
    }

    #[test]
    fn display_stage_mature_threshold() {
        assert_eq!(display_stage(CardState::Review, 21.0), "mature");
        assert_eq!(display_stage(CardState::Review, 20.9), "consolidating");
        assert_eq!(display_stage(CardState::Learning, 50.0), "learning");
        assert_eq!(display_stage(CardState::Relearning, 1.0), "relearning");
        assert_eq!(display_stage(CardState::New, 0.0), "new");
    }
}
