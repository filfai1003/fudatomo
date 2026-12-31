//! Contenuti didattici: parser dei dataset TSV (vocabolario, grammatica) e
//! definizioni dei quattro mazzi principali.

use serde::{Deserialize, Serialize};

pub const VOCAB_TSV: &str = include_str!("../../assets/content/vocab.tsv");
pub const GRAMMAR_TSV: &str = include_str!("../../assets/content/grammar.tsv");

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct VocabEntry {
    pub word: String,
    pub reading: String,
    pub kanji: String,
    pub meaning_it: String,
    pub pos: String,
    pub example_jp: String,
    pub example_it: String,
    pub difficulty: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GrammarExample {
    pub jp: String,
    pub it: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GrammarEntry {
    pub id: String,
    pub structure: String,
    pub meaning_it: String,
    pub rules: Vec<String>,
    pub examples: Vec<GrammarExample>,
    pub exception: String,
    pub comparison: String,
    pub level: String,
    pub difficulty: i64,
}

/// Analizza il dataset del vocabolario (8 colonne separate da tabulazione).
pub fn parse_vocab_tsv(tsv: &str) -> Result<Vec<VocabEntry>, String> {
    let mut out = Vec::new();
    for (i, line) in tsv.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 8 {
            return Err(format!(
                "vocab.tsv riga {}: attese 8 colonne, trovate {}",
                i + 1,
                cols.len()
            ));
        }
        let difficulty: i64 = cols[7].trim().parse().unwrap_or(1);
        let entry = VocabEntry {
            word: cols[0].trim().to_string(),
            reading: cols[1].trim().to_string(),
            kanji: cols[2].trim().to_string(),
            meaning_it: cols[3].trim().to_string(),
            pos: cols[4].trim().to_string(),
            example_jp: cols[5].trim().to_string(),
            example_it: cols[6].trim().to_string(),
            difficulty: difficulty.clamp(1, 5),
        };
        if entry.word.is_empty() || entry.reading.is_empty() || entry.meaning_it.is_empty() {
            return Err(format!("vocab.tsv riga {}: campi obbligatori mancanti", i + 1));
        }
        out.push(entry);
    }
    Ok(out)
}

/// Analizza il dataset della grammatica (10 colonne separate da tabulazione).
pub fn parse_grammar_tsv(tsv: &str) -> Result<Vec<GrammarEntry>, String> {
    let mut out = Vec::new();
    for (i, line) in tsv.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 10 {
            return Err(format!(
                "grammar.tsv riga {}: attese 10 colonne, trovate {}",
                i + 1,
                cols.len()
            ));
        }
        let split = |s: &str| -> Vec<String> {
            s.split('|')
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect()
        };
        let jp = split(cols[4]);
        let it = split(cols[5]);
        let mut examples = Vec::new();
        for (idx, j) in jp.iter().enumerate() {
            let translation = it.get(idx).cloned().unwrap_or_default();
            examples.push(GrammarExample {
                jp: j.clone(),
                it: translation,
            });
        }
        let difficulty: i64 = cols[9].trim().parse().unwrap_or(2);
        let entry = GrammarEntry {
            id: cols[0].trim().to_string(),
            structure: cols[1].trim().to_string(),
            meaning_it: cols[2].trim().to_string(),
            rules: split(cols[3]),
            examples,
            exception: cols[6].trim().to_string(),
            comparison: cols[7].trim().to_string(),
            level: cols[8].trim().to_string(),
            difficulty: difficulty.clamp(1, 5),
        };
        if entry.id.is_empty() || entry.structure.is_empty() || entry.meaning_it.is_empty() {
            return Err(format!(
                "grammar.tsv riga {}: campi obbligatori mancanti",
                i + 1
            ));
        }
        out.push(entry);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeckSeed {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub kind: String,
    pub sort_order: i64,
    pub unlock_rule: serde_json::Value,
}

/// I quattro mazzi principali con le regole di sblocco progressivo.
pub fn deck_defs() -> Vec<DeckSeed> {
    vec![
        DeckSeed {
            id: "deck-hiragana".into(),
            slug: "hiragana".into(),
            name: "Hiragana".into(),
            description: "I 46 caratteri di base dell'hiragana. Kana piccoli, dakuten e combinazioni vengono introdotti dinamicamente quando i componenti sono stati imparati.".into(),
            kind: "kana".into(),
            sort_order: 0,
            unlock_rule: serde_json::json!({"type": "open", "skippable": false}),
        },
        DeckSeed {
            id: "deck-katakana".into(),
            slug: "katakana".into(),
            name: "Katakana".into(),
            description: "I 46 caratteri di base del katakana, con dakuten, yōon e suoni estesi usati nei prestiti linguistici.".into(),
            kind: "kana".into(),
            sort_order: 1,
            unlock_rule: serde_json::json!({
                "type": "complete_deck",
                "deck": "hiragana",
                "min_base_cards": 46,
                "skippable": true,
                "message": "Completa gli Hiragana per sbloccare i Katakana."
            }),
        },
        DeckSeed {
            id: "deck-vocabolario".into(),
            slug: "vocabolario".into(),
            name: "Vocabolario".into(),
            description: "Circa 500 vocaboli iniziali in giapponese con lettura, significato italiano, esempio d'uso e categoria grammaticale. Studiabili in entrambe le direzioni.".into(),
            kind: "vocab".into(),
            sort_order: 2,
            unlock_rule: serde_json::json!({
                "type": "complete_deck",
                "deck": "hiragana",
                "min_base_cards": 46,
                "skippable": true,
                "message": "Completa gli Hiragana per sbloccare il Vocabolario."
            }),
        },
        DeckSeed {
            id: "deck-grammatica".into(),
            slug: "grammatica".into(),
            name: "Grammatica".into(),
            description: "Circa 120 strutture grammaticali con regole, esempi, eccezioni e confronti, dal livello N5 in su.".into(),
            kind: "grammar".into(),
            sort_order: 3,
            unlock_rule: serde_json::json!({
                "type": "learned_cards",
                "deck": "vocabolario",
                "min_cards": 10,
                "skippable": true,
                "message": "Impara almeno 10 vocaboli per sbloccare la Grammatica."
            }),
        },
    ]
}

/// Livelli di conoscenza richiesti nell'onboarding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnboardingLevel {
    AbsoluteBeginner,
    KnowsHiragana,
    KnowsKatakana,
    KnowsBoth,
    KnowsSomeVocab,
    Advanced,
}

impl OnboardingLevel {
    pub fn from_str(s: &str) -> Self {
        match s {
            "knows_hiragana" => OnboardingLevel::KnowsHiragana,
            "knows_katakana" => OnboardingLevel::KnowsKatakana,
            "knows_both" => OnboardingLevel::KnowsBoth,
            "knows_some_vocab" => OnboardingLevel::KnowsSomeVocab,
            "advanced" => OnboardingLevel::Advanced,
            _ => OnboardingLevel::AbsoluteBeginner,
        }
    }
    pub fn label_it(&self) -> &'static str {
        match self {
            OnboardingLevel::AbsoluteBeginner => "Principiante assoluto",
            OnboardingLevel::KnowsHiragana => "Conosco già gli Hiragana",
            OnboardingLevel::KnowsKatakana => "Conosco già i Katakana",
            OnboardingLevel::KnowsBoth => "Conosco entrambi",
            OnboardingLevel::KnowsSomeVocab => "Conosco già alcuni vocaboli",
            OnboardingLevel::Advanced => "Utente avanzato",
        }
    }
    /// Livelli che implicano prerequisiti già superati.
    pub fn implies_prerequisites(&self) -> bool {
        matches!(self, OnboardingLevel::Advanced | OnboardingLevel::KnowsSomeVocab)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vocab_dataset_has_500_entries() {
        let entries = parse_vocab_tsv(VOCAB_TSV).expect("vocab.tsv valido");
        assert_eq!(entries.len(), 500, "attesi 500 vocaboli");
        let mut words = std::collections::HashSet::new();
        for e in &entries {
            assert!(words.insert(e.word.clone()), "duplicato: {}", e.word);
            assert!(!e.reading.is_empty());
            assert!(!e.meaning_it.is_empty());
            assert!(!e.example_jp.is_empty());
            assert!((1..=5).contains(&e.difficulty));
        }
    }

    #[test]
    fn grammar_dataset_has_120_entries() {
        let entries = parse_grammar_tsv(GRAMMAR_TSV).expect("grammar.tsv valido");
        assert_eq!(entries.len(), 120, "attesi 120 elementi di grammatica");
        let mut ids = std::collections::HashSet::new();
        for e in &entries {
            assert!(ids.insert(e.id.clone()), "id duplicato: {}", e.id);
            assert!(!e.rules.is_empty(), "regole mancanti per {}", e.id);
            assert!(!e.examples.is_empty(), "esempi mancanti per {}", e.id);
        }
    }

    #[test]
    fn deck_defs_have_unlock_rules() {
        let decks = deck_defs();
        assert_eq!(decks.len(), 4);
        assert_eq!(decks[0].slug, "hiragana");
        assert_eq!(decks[0].unlock_rule["type"], "open");
        assert_eq!(decks[2].unlock_rule["deck"], "hiragana");
        assert_eq!(decks[3].unlock_rule["min_cards"], 10);
    }
}
