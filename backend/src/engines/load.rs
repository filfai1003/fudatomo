//! Load Engine — Learning Capacity, budget adattivo delle nuove carte e recupero graduale.
//!
//! La Learning Capacity (0–100) misura quanto bene l'utente sta assorbendo il carico
//! attuale. Le soglie sono parametri configurabili, non valori scientifici universali:
//! - `< 40`: possibile sovraccarico
//! - `40–74`: carico moderato
//! - `75–90`: carico ottimale
//! - `> 90`: margine per aumentare gradualmente il carico

use crate::models::NewCardOverrides;
use serde::{Deserialize, Serialize};

pub const BAND_OVERLOAD_MAX: f64 = 40.0;
pub const BAND_MODERATE_MAX: f64 = 75.0;
pub const BAND_OPTIMAL_MAX: f64 = 90.0;
pub const SPEED_TARGET_MS: f64 = 7000.0;
/// Giorni consecutivi in zona alta necessari prima di aumentare il carico.
pub const ESCALATION_STREAK: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CapacityBand {
    Overload,
    Moderate,
    Optimal,
    HighHeadroom,
}

impl CapacityBand {
    pub fn from_capacity(capacity: f64) -> Self {
        if capacity < BAND_OVERLOAD_MAX {
            CapacityBand::Overload
        } else if capacity < BAND_MODERATE_MAX {
            CapacityBand::Moderate
        } else if capacity <= BAND_OPTIMAL_MAX {
            CapacityBand::Optimal
        } else {
            CapacityBand::HighHeadroom
        }
    }
    pub fn label_it(&self) -> &'static str {
        match self {
            CapacityBand::Overload => "Possibile sovraccarico",
            CapacityBand::Moderate => "Carico moderato",
            CapacityBand::Optimal => "Zona ottimale",
            CapacityBand::HighHeadroom => "Margine disponibile",
        }
    }
    pub fn key(&self) -> &'static str {
        match self {
            CapacityBand::Overload => "overload",
            CapacityBand::Moderate => "moderate",
            CapacityBand::Optimal => "optimal",
            CapacityBand::HighHeadroom => "high_headroom",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, schemars::JsonSchema)]
pub struct EngineDecision {
    /// Tipo di decisione: `capacity`, `budget`, `recovery`, `pause`, `consistency`.
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityInput {
    pub accuracy: f64,
    pub retention: f64,
    pub avg_response_ms: f64,
    pub due_today: u32,
    pub overdue: u32,
    pub new_planned: u32,
    pub daily_minutes: u32,
    pub active_days_last_7: u32,
    pub active_days_last_14: u32,
    pub total_reviews: u64,
    pub avg_stability_days: f64,
    pub matured_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CapacityResult {
    pub capacity: f64,
    pub band: CapacityBand,
    pub accuracy_score: f64,
    pub speed_score: f64,
    pub retention_score: f64,
    pub workload_score: f64,
    pub consistency_score: f64,
    /// Ripetizioni stimabili nel tempo disponibile oggi.
    pub review_capacity: u32,
    /// Quante carte arretrate mostrare al massimo oggi (recupero graduale).
    pub overdue_recovery_cap: u32,
    /// Pressione stimata del carico (1.0 = carico pari alla capacità giornaliera).
    pub pressure: f64,
    pub explanations: Vec<EngineDecision>,
}

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// Calcola la Learning Capacity e le metriche derivate.
pub fn compute_capacity(input: &CapacityInput) -> CapacityResult {
    let daily_minutes = input.daily_minutes.max(1) as f64;
    let avg_ms = input.avg_response_ms.max(2500.0);
    let review_capacity = ((daily_minutes * 60_000.0) / avg_ms).floor().max(5.0).min(5000.0) as u32;

    let pressure = (input.due_today as f64 + 1.3 * input.overdue as f64 + 1.5 * input.new_planned as f64)
        / review_capacity as f64;

    let accuracy = clamp01(input.accuracy);
    let retention = if input.total_reviews == 0 {
        accuracy
    } else {
        clamp01(input.retention)
    };

    // Utente senza storico: valore neutro, il motore dichiara di essere in calibrazione.
    if input.total_reviews == 0 {
        let overdue = input.overdue;
        let recovery_cap = gradual_recovery_cap(overdue, review_capacity);
        return CapacityResult {
            capacity: 80.0,
            band: CapacityBand::Optimal,
            accuracy_score: 80.0,
            speed_score: 80.0,
            retention_score: 80.0,
            workload_score: 80.0,
            consistency_score: 80.0,
            review_capacity,
            overdue_recovery_cap: recovery_cap,
            pressure,
            explanations: vec![EngineDecision {
                kind: "capacity".into(),
                title: "Capacità in calibrazione".into(),
                detail: "Non ci sono ancora abbastanza ripetizioni: partiamo da un carico prudente e osserviamo le prime sessioni.".into(),
                impact: "Nessuna modifica al piano iniziale".into(),
            }],
        };
    }

    let accuracy_score = 100.0 * accuracy;
    let speed_score = 100.0 * clamp01(SPEED_TARGET_MS / avg_ms);
    let retention_score = 100.0 * retention;
    let workload_score = if pressure <= 0.6 {
        100.0
    } else {
        100.0 * (1.0 - clamp01((pressure - 0.6) / 1.0))
    };
    let consistency_score = 100.0
        * clamp01(0.6 * (input.active_days_last_7 as f64 / 4.0) + 0.4 * (input.active_days_last_14 as f64 / 8.0));

    // I pesi danno più rilevanza a accuratezza e ritenzione, bilanciate dal carico.
    let capacity = (0.28 * accuracy_score
        + 0.12 * speed_score
        + 0.27 * retention_score
        + 0.23 * workload_score
        + 0.10 * consistency_score)
        .clamp(0.0, 100.0);

    let band = CapacityBand::from_capacity(capacity);
    let overdue_recovery_cap = gradual_recovery_cap(input.overdue, review_capacity);

    let mut explanations = Vec::new();
    explanations.push(EngineDecision {
        kind: "capacity".into(),
        title: format!("Capacità di apprendimento {:.0}/100 — {}", capacity, band.label_it()),
        detail: format!(
            "Accuratezza {:.0}%, ritenzione {:.0}%, velocità media {:.1} s, pressione del carico {:.2}x rispetto alla capacità giornaliera ({} ripetizioni stimate in {} minuti).",
            accuracy * 100.0,
            retention * 100.0,
            avg_ms / 1000.0,
            pressure,
            review_capacity,
            daily_minutes
        ),
        impact: match band {
            CapacityBand::Overload => "Priorità alle ripetizioni, nuove carte ridotte".into(),
            CapacityBand::Moderate => "Nuove carte leggermente ridotte".into(),
            CapacityBand::Optimal => "Carico mantenuto stabile".into(),
            CapacityBand::HighHeadroom => "Possibile aumento graduale delle nuove carte".into(),
        },
    });

    if input.overdue > 0 {
        explanations.push(EngineDecision {
            kind: "recovery".into(),
            title: format!("{} carte arretrate", input.overdue),
            detail: format!(
                "Per evitare accumuli mostriamo al massimo {} carte arretrate oggi; le più urgenti vengono prima. I progressi non vengono azzerati.",
                overdue_recovery_cap
            ),
            impact: format!("Limite giornaliero di recupero: {}", overdue_recovery_cap),
        });
    }

    if input.avg_stability_days > 0.0 {
        explanations.push(EngineDecision {
            kind: "memory".into(),
            title: format!("Stabilità media {:.1} giorni", input.avg_stability_days),
            detail: format!(
                "Il {:.0}% delle carte è in fase matura. Le conoscenze solide richiedono meno ripetizioni.",
                input.matured_ratio * 100.0
            ),
            impact: "Nessuna azione diretta".into(),
        });
    }

    CapacityResult {
        capacity,
        band,
        accuracy_score,
        speed_score,
        retention_score,
        workload_score,
        consistency_score,
        review_capacity,
        overdue_recovery_cap,
        pressure,
        explanations,
    }
}

/// Limite giornaliero di carte arretrate: non mostra tutti gli arretrati insieme.
pub fn gradual_recovery_cap(overdue: u32, review_capacity: u32) -> u32 {
    if overdue == 0 {
        return 0;
    }
    let soft = ((overdue as f64) * 0.5).ceil() as u32;
    overdue.min(soft.max(3)).min(review_capacity.max(1))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DayMode {
    Standard,
    Light,
    Pause,
    Intensive,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BudgetDeck {
    pub slug: String,
    pub base: u32,
    pub budget: u32,
    pub multiplier: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BudgetPlan {
    pub decks: Vec<BudgetDeck>,
    pub decisions: Vec<EngineDecision>,
    pub day_mode: DayMode,
    /// Se true il motore consiglia di dare priorità assoluta alle ripetizioni.
    pub reviews_first: bool,
    pub multiplier: f64,
}

/// Calcola il budget giornaliero di nuove carte per ogni mazzo.
///
/// L'aumento è graduale: richiede [`ESCALATION_STREAK`] giorni consecutivi in zona
/// alta e non supera +1 carta per mazzo al giorno. Una singola sessione positiva
/// non fa mai salire il carico.
pub fn compute_budget(
    base: &NewCardOverrides,
    capacity: f64,
    recent_capacities: &[f64],
    day_mode: DayMode,
) -> BudgetPlan {
    let mut decisions = Vec::new();

    if day_mode == DayMode::Pause {
        decisions.push(EngineDecision {
            kind: "pause".into(),
            title: "Pausa programmata".into(),
            detail: "Oggi è una giornata di pausa: nessuna nuova carta e nessuna scadenza arretrata viene azzerata.".into(),
            impact: "Nuove carte: 0".into(),
        });
        return BudgetPlan {
            decks: deck_budgets(base, |_| (0, 0.0, "Pausa programmata".to_string())),
            decisions,
            day_mode,
            reviews_first: true,
            multiplier: 0.0,
        };
    }

    let band = CapacityBand::from_capacity(capacity);
    let high_streak = recent_capacities
        .iter()
        .rev()
        .take(ESCALATION_STREAK)
        .filter(|c| **c > BAND_OPTIMAL_MAX)
        .count();
    let overload_streak = recent_capacities
        .iter()
        .rev()
        .take(2)
        .filter(|c| **c < BAND_OVERLOAD_MAX)
        .count();

    let mut multiplier = match band {
        CapacityBand::Overload => {
            if overload_streak >= 2 {
                0.5
            } else {
                0.7
            }
        }
        CapacityBand::Moderate => 0.8,
        CapacityBand::Optimal => 1.0,
        CapacityBand::HighHeadroom => {
            if high_streak >= ESCALATION_STREAK {
                1.15
            } else {
                1.0
            }
        }
    };

    match day_mode {
        DayMode::Light => multiplier *= 0.5,
        DayMode::Intensive => multiplier *= 1.3,
        _ => {}
    }

    let reviews_first = matches!(band, CapacityBand::Overload) || matches!(day_mode, DayMode::Light);

    let mut decision = EngineDecision {
        kind: "budget".into(),
        title: format!("Nuove carte: {:.0}% del programma", multiplier * 100.0),
        detail: match band {
            CapacityBand::Overload => "La capacità di apprendimento è sotto 40: riduciamo le nuove carte e diamo priorità alle ripetizioni per evitare sovraccarico.".into(),
            CapacityBand::Moderate => "Carico moderato: riduciamo leggermente le nuove carte finché le prestazioni non si stabilizzano.".into(),
            CapacityBand::Optimal => "Carico nella zona ottimale: manteniamo il programma stabile.".into(),
            CapacityBand::HighHeadroom => {
                if high_streak >= ESCALATION_STREAK {
                    "Capacity sopra 90 da più giorni: aumentiamo le nuove carte di una unità al massimo per mazzo.".into()
                } else {
                    "Capacity alta, ma serve ancora costanza: aspettiamo giorni consecutivi in zona alta prima di aumentare.".into()
                }
            }
        },
        impact: match day_mode {
            DayMode::Light => "Giornata leggera: budget dimezzato".into(),
            DayMode::Intensive => "Modalità intensiva: budget aumentato del 30%".into(),
            _ => format!("Nuove carte al {:.0}% del valore che hai impostato", multiplier * 100.0),
        },
    };
    if day_mode == DayMode::Light {
        decision.title = format!("Giornata leggera — {}", decision.title);
    } else if day_mode == DayMode::Intensive {
        decision.title = format!("Modalità intensiva — {}", decision.title);
    }
    decisions.push(decision);

    if matches!(band, CapacityBand::HighHeadroom) && high_streak < ESCALATION_STREAK {
        decisions.push(EngineDecision {
            kind: "budget".into(),
            title: "Aumento sospeso in attesa di conferme".into(),
            detail: format!(
                "L'aumento del carico richiede {} giorni consecutivi con capacità di apprendimento sopra 90 (attuali: {}).",
                ESCALATION_STREAK, high_streak
            ),
            impact: "Budget invariato".into(),
        });
    }

    let decks = deck_budgets(base, |base_cards| {
        if base_cards == 0 {
            return (0, 0.0, "Nessuna nuova carta prevista per questo mazzo".to_string());
        }
        let target = if multiplier > 1.0 {
            (base_cards as f64 * multiplier).ceil()
        } else {
            (base_cards as f64 * multiplier).round()
        };
        let budget = if multiplier >= 1.0 {
            // Crescita mai superiore a +1 carta al giorno per mazzo.
            (target as u32).min(base_cards + 1)
        } else if multiplier == 0.0 {
            0
        } else {
            (target as u32).max(if multiplier < 0.6 { 0 } else { 1 })
        };
        let reason = match band {
            CapacityBand::Overload => "Ridotte per sovraccarico".into(),
            CapacityBand::Moderate => "Ridotte per carico moderato".into(),
            CapacityBand::Optimal => "Programma standard".into(),
            CapacityBand::HighHeadroom if high_streak >= ESCALATION_STREAK => {
                "Aumento graduale (+1 max)".into()
            }
            CapacityBand::HighHeadroom => "Programma standard".into(),
        };
        (budget, multiplier, reason)
    });

    BudgetPlan {
        decks,
        decisions,
        day_mode,
        reviews_first,
        multiplier,
    }
}

fn deck_budgets<F>(base: &NewCardOverrides, f: F) -> Vec<BudgetDeck>
where
    F: Fn(u32) -> (u32, f64, String),
{
    let entries = [
        ("hiragana", base.hiragana),
        ("katakana", base.katakana),
        ("vocabolario", base.vocabolario),
        ("grammatica", base.grammatica),
    ];
    entries
        .iter()
        .map(|(slug, base_cards)| {
            let (budget, multiplier, reason) = f(*base_cards);
            BudgetDeck {
                slug: slug.to_string(),
                base: *base_cards,
                budget,
                multiplier,
                reason,
            }
        })
        .collect()
}

/// Giorno della settimana: suggerisce un giorno leggero se l'utente studia poco di frequente.
pub fn suggest_light_day(active_days_last_7: u32, overloaded_days_last_7: u32) -> Option<&'static str> {
    if overloaded_days_last_7 >= 3 {
        Some("Più di metà della settimana è in sovraccarico: inserisci una giornata leggera per consolidare senza accumulare arretrati.")
    } else if active_days_last_7 >= 7 {
        Some("Hai studiato tutti i giorni: una giornata leggera mantiene alta la costanza senza stancarti.")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> CapacityInput {
        CapacityInput {
            accuracy: 0.9,
            retention: 0.9,
            avg_response_ms: 5000.0,
            due_today: 20,
            overdue: 0,
            new_planned: 15,
            daily_minutes: 30,
            active_days_last_7: 7,
            active_days_last_14: 12,
            total_reviews: 300,
            avg_stability_days: 12.0,
            matured_ratio: 0.4,
        }
    }

    #[test]
    fn no_history_returns_neutral_capacity() {
        let mut i = base_input();
        i.total_reviews = 0;
        let r = compute_capacity(&i);
        assert_eq!(r.capacity, 80.0);
        assert_eq!(r.band, CapacityBand::Optimal);
        assert!(!r.explanations.is_empty());
    }

    #[test]
    fn good_performance_is_high() {
        let r = compute_capacity(&base_input());
        assert!(r.capacity > 80.0, "capacity={}", r.capacity);
    }

    #[test]
    fn poor_accuracy_drops_capacity() {
        let mut i = base_input();
        i.accuracy = 0.4;
        i.retention = 0.4;
        i.avg_response_ms = 20000.0;
        i.due_today = 200;
        let r = compute_capacity(&i);
        assert!(r.capacity < 50.0, "capacity={}", r.capacity);
    }

    #[test]
    fn heavy_backlog_reduces_capacity_and_caps_recovery() {
        let mut i = base_input();
        i.overdue = 100;
        i.due_today = 120;
        i.daily_minutes = 15;
        let r = compute_capacity(&i);
        assert!(r.overdue_recovery_cap < 100);
        assert!(r.overdue_recovery_cap <= r.review_capacity);
    }

    #[test]
    fn recovery_cap_never_shows_everything_at_once() {
        assert_eq!(gradual_recovery_cap(0, 50), 0);
        assert_eq!(gradual_recovery_cap(2, 50), 2);
        assert_eq!(gradual_recovery_cap(10, 50), 5);
        assert_eq!(gradual_recovery_cap(100, 40), 40);
    }

    #[test]
    fn band_thresholds() {
        assert_eq!(CapacityBand::from_capacity(39.9), CapacityBand::Overload);
        assert_eq!(CapacityBand::from_capacity(40.0), CapacityBand::Moderate);
        assert_eq!(CapacityBand::from_capacity(74.9), CapacityBand::Moderate);
        assert_eq!(CapacityBand::from_capacity(75.0), CapacityBand::Optimal);
        assert_eq!(CapacityBand::from_capacity(90.0), CapacityBand::Optimal);
        assert_eq!(CapacityBand::from_capacity(90.1), CapacityBand::HighHeadroom);
    }

    #[test]
    fn budget_optimal_keeps_base() {
        let plan = compute_budget(&NewCardOverrides::default(), 80.0, &[80.0, 80.0, 80.0], DayMode::Standard);
        let vocab = plan.decks.iter().find(|d| d.slug == "vocabolario").unwrap();
        assert_eq!(vocab.budget, 5);
        assert_eq!(plan.multiplier, 1.0);
    }

    #[test]
    fn budget_does_not_increase_after_single_good_day() {
        let plan = compute_budget(&NewCardOverrides::default(), 95.0, &[80.0, 80.0, 95.0], DayMode::Standard);
        let vocab = plan.decks.iter().find(|d| d.slug == "vocabolario").unwrap();
        assert_eq!(vocab.budget, 5);
    }

    #[test]
    fn budget_increases_gradually_after_streak_and_caps_at_one() {
        let plan = compute_budget(&NewCardOverrides::default(), 95.0, &[95.0, 95.0, 95.0], DayMode::Standard);
        let vocab = plan.decks.iter().find(|d| d.slug == "vocabolario").unwrap();
        assert_eq!(vocab.budget, 6, "+1 max per deck per day");
        let gram = plan.decks.iter().find(|d| d.slug == "grammatica").unwrap();
        assert_eq!(gram.budget, 2);
    }

    #[test]
    fn budget_reduces_on_overload() {
        let plan = compute_budget(&NewCardOverrides::default(), 30.0, &[30.0, 30.0], DayMode::Standard);
        assert_eq!(plan.multiplier, 0.5);
        let vocab = plan.decks.iter().find(|d| d.slug == "vocabolario").unwrap();
        assert_eq!(vocab.budget, 3);
        assert!(plan.reviews_first);
    }

    #[test]
    fn budget_light_and_pause_days() {
        let light = compute_budget(&NewCardOverrides::default(), 80.0, &[80.0], DayMode::Light);
        let vocab = light.decks.iter().find(|d| d.slug == "vocabolario").unwrap();
        assert_eq!(vocab.budget, 3);
        let gram = light.decks.iter().find(|d| d.slug == "grammatica").unwrap();
        assert_eq!(gram.budget, 1, "grammatica: 1 al giorno, dimezzata con arrotondamento minimo");
        let pause = compute_budget(&NewCardOverrides::default(), 80.0, &[80.0], DayMode::Pause);
        assert!(pause.decks.iter().all(|d| d.budget == 0));
    }
}
