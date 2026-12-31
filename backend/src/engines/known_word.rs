//! Known Word Detection — riconoscimento dei vocaboli già conosciuti.
//!
//! Alla prima presentazione di un vocabolo (in una direzione):
//! - Good/Easy → probabilmente già conosciuto: non consuma il budget delle nuove
//!   carte, non conta come "appreso con Fudatomo", ma viene programmato per una verifica.
//! - Hard → da consolidare: entra nell'apprendimento normale.
//! - Again → normale apprendimento.
//!
//! Il sistema è applicato separatamente alle due direzioni (jp→it e it→jp).

use crate::engines::memory::{AGAIN, EASY, GOOD, HARD};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct KnownWordDecision {
    /// La parola è classificata come già conosciuta prima di Fudatomo.
    pub known_before: bool,
    /// Parola da consolidare (Difficile alla prima esposizione).
    pub consolidate: bool,
    /// Consuma il budget delle nuove carte.
    pub consume_new_budget: bool,
    /// Va conteggiata tra i nuovi contenuti appresi con Fudatomo.
    pub count_as_learned: bool,
    /// Viene comunque programmata per una verifica futura.
    pub schedule_verification: bool,
    /// Spiegazione mostrata all'utente.
    pub explanation_it: String,
}

/// Decide come trattare una risposta.
///
/// `card_kind` è "vocabolario"/"vocab" per i vocaboli; gli altri mazzi non
/// applicano il Known Word Detection.
pub fn decide(card_kind: &str, direction: &str, first_exposure: bool, rating: i32) -> KnownWordDecision {
    let is_vocab = matches!(card_kind, "vocab" | "vocabolario" | "vocabulary");
    let dir_label = match direction {
        "it_jp" => "italiano → giapponese",
        "jp_it" => "giapponese → italiano",
        _ => direction,
    };
    if !is_vocab || !first_exposure {
        return KnownWordDecision {
            known_before: false,
            consolidate: false,
            consume_new_budget: true,
            count_as_learned: true,
            schedule_verification: true,
            explanation_it: String::new(),
        };
    }
    match rating {
        GOOD | EASY => KnownWordDecision {
            known_before: true,
            consolidate: false,
            consume_new_budget: false,
            count_as_learned: false,
            schedule_verification: true,
            explanation_it: format!(
                "Sembra che tu conosca già questa parola nella direzione {dir_label}: non consuma il budget delle nuove carte e non viene conteggiata come appresa con Fudatomo, ma sarà verificata di nuovo più avanti."
            ),
        },
        HARD => KnownWordDecision {
            known_before: false,
            consolidate: true,
            consume_new_budget: true,
            count_as_learned: true,
            schedule_verification: true,
            explanation_it: format!(
                "Parola da consolidare nella direzione {dir_label}: entra nel normale apprendimento con un rinforzo nei prossimi giorni."
            ),
        },
        _ => KnownWordDecision {
            known_before: false,
            consolidate: false,
            consume_new_budget: true,
            count_as_learned: true,
            schedule_verification: true,
            explanation_it: format!(
                "Parola nuova nella direzione {dir_label}: inserita nel normale processo di apprendimento."
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_and_easy_mark_known_without_consuming_budget() {
        for rating in [GOOD, EASY] {
            let d = decide("vocab", "jp_it", true, rating);
            assert!(d.known_before);
            assert!(!d.consume_new_budget);
            assert!(!d.count_as_learned);
            assert!(d.schedule_verification);
            assert!(!d.consolidate);
        }
    }

    #[test]
    fn hard_marks_for_consolidation() {
        let d = decide("vocab", "it_jp", true, HARD);
        assert!(!d.known_before);
        assert!(d.consolidate);
        assert!(d.consume_new_budget);
        assert!(d.count_as_learned);
    }

    #[test]
    fn again_is_normal_learning() {
        let d = decide("vocab", "jp_it", true, AGAIN);
        assert!(!d.known_before);
        assert!(!d.consolidate);
        assert!(d.consume_new_budget);
        assert!(d.count_as_learned);
    }

    #[test]
    fn only_first_exposure_applies() {
        let d = decide("vocab", "jp_it", false, GOOD);
        assert!(!d.known_before);
        assert!(d.consume_new_budget);
        assert!(d.count_as_learned);
    }

    #[test]
    fn kana_and_grammar_never_known_word() {
        let d = decide("kana", "default", true, GOOD);
        assert!(!d.known_before);
        assert!(d.consume_new_budget);
        assert!(d.count_as_learned);
    }
}
