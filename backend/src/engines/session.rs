//! Session Engine — costruzione della coda di studio.
//!
//! Regole:
//! - Le ripetizioni scadute hanno priorità e sono ordinate per urgenza
//!   (scadenza più vecchia prima, poi stabilità più bassa).
//! - Le carte arretrate sono limitate dal recupero graduale (`overdue_recovery_cap`).
//! - Le nuove carte rispettano il budget giornaliero per mazzo meno quelle già usate.
//! - Per il vocabolario le due direzioni sono candidate indipendenti e la quota
//!   segue la distribuzione configurata.
//! - Le combinazioni kana sono candidate solo se entrambi i componenti sono disponibili.
//! - Lo studio anticipato (`include_early`) aggiunge carte future in coda, marcate
//!   `was_early`, senza riprogrammare le scadenze originali.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, schemars::JsonSchema)]
pub struct QueueItem {
    pub card_id: String,
    pub deck_slug: String,
    pub direction: String,
    pub kind: String,
    pub is_new: bool,
    pub was_early: bool,
    pub free_mode: bool,
    /// Nuova carta extra oltre il programma giornaliero (distinguibile in UI).
    #[serde(default)]
    pub is_extra: bool,
    #[serde(default)]
    pub requeues: u32,
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub card_id: String,
    pub deck_slug: String,
    pub direction: String,
    pub card_kind: String,
    /// new | learning | review | relearning
    pub state: String,
    pub due_at: Option<i64>,
    pub stability: f64,
    pub lapses: i64,
    pub reps: i64,
    /// new | learned | existing | placement
    pub origin: String,
    /// Per le combinazioni kana: entrambi i componenti sono disponibili.
    pub combo_eligible: bool,
    /// Quota della direzione (per il vocabolario bidirezionale).
    pub direction_weight: f64,
}

impl Candidate {
    pub fn is_new(&self) -> bool {
        self.state == "new" || self.reps == 0
    }
}

#[derive(Debug, Clone)]
pub struct QueueConfig {
    pub now_ms: i64,
    pub max_reviews: u32,
    pub overdue_cutoff_ms: i64,
    pub overdue_recovery_cap: Option<u32>,
    /// deck slug -> nuove carte ancora disponibili oggi (budget - già usate).
    pub new_available: HashMap<String, u32>,
    pub initial_new_used: HashMap<String, u32>,
    pub directions_enabled: HashSet<String>,
    pub include_new: bool,
    pub include_early: bool,
    pub free_mode: bool,
    pub reviews_first: bool,
    pub max_items: usize,
    /// Una nuova carta ogni N ripetizioni (interleaving).
    pub interleave_new_every: u32,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            now_ms: 0,
            max_reviews: 100,
            overdue_cutoff_ms: 0,
            overdue_recovery_cap: None,
            new_available: HashMap::new(),
            initial_new_used: HashMap::new(),
            directions_enabled: HashSet::new(),
            include_new: true,
            include_early: false,
            free_mode: false,
            reviews_first: false,
            max_items: 200,
            interleave_new_every: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueBuild {
    pub items: Vec<QueueItem>,
    pub reviews_count: usize,
    pub new_count: usize,
    pub early_count: usize,
    pub skipped_overdue: u32,
    pub new_used: HashMap<String, u32>,
    pub notes: Vec<String>,
}

fn direction_allowed(c: &Candidate, cfg: &QueueConfig) -> bool {
    if c.deck_slug == "vocabolario" || c.deck_slug == "vocab" {
        cfg.directions_enabled.is_empty() || cfg.directions_enabled.contains(&c.direction)
    } else {
        true
    }
}

/// Costruisce la coda di studio a partire dai candidati.
pub fn build_queue(candidates: &[Candidate], cfg: &QueueConfig) -> QueueBuild {
    let mut notes = Vec::new();

    // ---- Ripetizioni scadute ----
    let mut reviews: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| !c.is_new())
        .filter(|c| direction_allowed(c, cfg))
        .filter(|c| c.due_at.map(|d| d <= cfg.now_ms).unwrap_or(false))
        .collect();
    // Urgenza: scadenza più vecchia prima, poi stabilità più bassa, poi più errori.
    reviews.sort_by(|a, b| {
        a.due_at
            .cmp(&b.due_at)
            .then(a.stability.partial_cmp(&b.stability).unwrap_or(std::cmp::Ordering::Equal))
            .then(b.lapses.cmp(&a.lapses))
    });

    let mut skipped_overdue = 0u32;
    let mut reviews_selected: Vec<&Candidate> = Vec::new();
    let mut overdue_taken = 0u32;
    for c in reviews {
        if reviews_selected.len() >= cfg.max_reviews as usize {
            break;
        }
        let is_overdue = c.due_at.map(|d| d < cfg.overdue_cutoff_ms).unwrap_or(false);
        if is_overdue {
            if let Some(cap) = cfg.overdue_recovery_cap {
                if overdue_taken >= cap {
                    skipped_overdue += 1;
                    continue;
                }
            }
            overdue_taken += 1;
        }
        reviews_selected.push(c);
    }
    if skipped_overdue > 0 {
        notes.push(format!(
            "{} carte arretrate sono state rimandate ai prossimi giorni per evitare sovraccarico.",
            skipped_overdue
        ));
    }

    // ---- Nuove carte ----
    let mut selected_new_cards: HashSet<String> = HashSet::new();
    let mut new_used = cfg.initial_new_used.clone();
    let mut new_selected: Vec<&Candidate> = Vec::new();
    let mut dir_selected: HashMap<String, f64> = HashMap::new();

    if cfg.include_new {
        let mut available: HashMap<String, u32> = cfg.new_available.clone();
        // Candidati nuovi eleggibili, nell'ordine fornito (ordinato per mazzo e difficoltà).
        let mut pool: Vec<&Candidate> = candidates
            .iter()
            .filter(|c| c.is_new())
            .filter(|c| direction_allowed(c, cfg))
            .filter(|c| c.combo_eligible)
            .filter(|c| c.card_kind != "kana_combination" || c.combo_eligible)
            .collect();

        loop {
            // Escludi carte già selezionate come nuove in questa sessione e mazzi esauriti.
            pool.retain(|c| {
                !selected_new_cards.contains(&c.card_id)
                    && available.get(&c.deck_slug).copied().unwrap_or(0) > 0
            });
            if pool.is_empty() {
                break;
            }
            // Round-robin tra i mazzi con budget residuo; per il vocabolario scegli la
            // direzione con il rapporto selezioni/quota più basso.
            let mut decks: Vec<String> = Vec::new();
            for c in &pool {
                if !decks.contains(&c.deck_slug) {
                    decks.push(c.deck_slug.clone());
                }
            }
            // priorità ai mazzi con meno selezioni fatte (bilanciamento)
            let mut picked: Option<&Candidate> = None;
            let mut best_score = f64::INFINITY;
            for c in &pool {
                let weight = if c.direction_weight > 0.0 { c.direction_weight } else { 1.0 };
                let selected = dir_selected.get(&c.direction).copied().unwrap_or(0.0);
                let mut score = selected / weight;
                // bilanciamento tra mazzi: penalizza leggermente i mazzi molto rappresentati
                let deck_count = new_selected.iter().filter(|s| s.deck_slug == c.deck_slug).count() as f64;
                score += deck_count * 0.01;
                if score < best_score {
                    best_score = score;
                    picked = Some(c);
                }
            }
            let Some(c) = picked else { break };
            selected_new_cards.insert(c.card_id.clone());
            let avail = available.entry(c.deck_slug.clone()).or_insert(0);
            if *avail > 0 {
                *avail -= 1;
            }
            *new_used.entry(c.deck_slug.clone()).or_insert(0) += 1;
            *dir_selected.entry(c.direction.clone()).or_insert(0.0) += 1.0;
            new_selected.push(c);
        }
    }

    // ---- Studio anticipato (carte future) ----
    let mut early_selected: Vec<&Candidate> = Vec::new();
    if cfg.include_early {
        let mut future: Vec<&Candidate> = candidates
            .iter()
            .filter(|c| !c.is_new())
            .filter(|c| direction_allowed(c, cfg))
            .filter(|c| c.due_at.map(|d| d > cfg.now_ms).unwrap_or(false))
            .collect();
        future.sort_by(|a, b| a.due_at.cmp(&b.due_at));
        let room = cfg.max_items.saturating_sub(reviews_selected.len() + new_selected.len());
        let early_limit = room.min(10);
        early_selected.extend(future.into_iter().take(early_limit));
        if !early_selected.is_empty() {
            notes.push(format!(
                "Studio anticipato: {} carte future non modificheranno le scadenze originali.",
                early_selected.len()
            ));
        }
    }

    // ---- Interleaving ----
    let mut items: Vec<QueueItem> = Vec::new();
    let make = |c: &Candidate, was_early: bool| QueueItem {
        card_id: c.card_id.clone(),
        deck_slug: c.deck_slug.clone(),
        direction: c.direction.clone(),
        kind: c.card_kind.clone(),
        is_new: c.is_new(),
        was_early,
        free_mode: cfg.free_mode,
        is_extra: false,
        requeues: 0,
    };

    let n_every = cfg.interleave_new_every.max(1) as usize;
    if cfg.reviews_first || new_selected.is_empty() || reviews_selected.is_empty() {
        items.extend(reviews_selected.iter().map(|c| make(c, false)));
        items.extend(new_selected.iter().map(|c| make(c, false)));
    } else {
        let mut r_idx = 0;
        let mut n_idx = 0;
        while r_idx < reviews_selected.len() || n_idx < new_selected.len() {
            let mut taken = 0;
            while taken < n_every && r_idx < reviews_selected.len() {
                items.push(make(reviews_selected[r_idx], false));
                r_idx += 1;
                taken += 1;
            }
            if n_idx < new_selected.len() {
                items.push(make(new_selected[n_idx], false));
                n_idx += 1;
            }
            if taken == 0 && r_idx >= reviews_selected.len() {
                while n_idx < new_selected.len() {
                    items.push(make(new_selected[n_idx], false));
                    n_idx += 1;
                }
            }
        }
    }
    items.extend(early_selected.iter().map(|c| make(c, true)));
    items.truncate(cfg.max_items);

    QueueBuild {
        reviews_count: items.iter().filter(|i| !i.is_new).count(),
        new_count: items.iter().filter(|i| i.is_new).count(),
        early_count: items.iter().filter(|i| i.was_early).count(),
        items,
        skipped_overdue,
        new_used,
        notes,
    }
}

/// Quando l'utente risponde "Di nuovo" a una carta in apprendimento, la carta
/// torna in coda (fino a un massimo di `max_requeues`).
pub fn requeue_item(item: &QueueItem, max_requeues: u32) -> Option<QueueItem> {
    if item.requeues >= max_requeues {
        return None;
    }
    let mut next = item.clone();
    next.requeues += 1;
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: &str, deck: &str, state: &str, due: Option<i64>, extra: Option<(&str, f64)>) -> Candidate {
        Candidate {
            card_id: id.into(),
            deck_slug: deck.into(),
            direction: extra.map(|e| e.0.to_string()).unwrap_or_else(|| "default".into()),
            card_kind: if deck == "vocabolario" { "vocab".into() } else { "kana".into() },
            state: state.into(),
            due_at: due,
            stability: 5.0,
            lapses: 0,
            reps: if state == "new" { 0 } else { 3 },
            origin: "new".into(),
            combo_eligible: true,
            direction_weight: extra.map(|e| e.1).unwrap_or(1.0),
        }
    }

    fn cfg(now: i64) -> QueueConfig {
        QueueConfig {
            now_ms: now,
            max_reviews: 100,
            overdue_cutoff_ms: now,
            ..Default::default()
        }
    }

    #[test]
    fn reviews_come_before_new_and_respect_budget() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.new_available.insert("hiragana".into(), 2);
        c.new_available.insert("vocabolario".into(), 3);
        let candidates = vec![
            cand("r1", "hiragana", "review", Some(now - 10_000), None),
            cand("n1", "hiragana", "new", None, None),
            cand("n2", "hiragana", "new", None, None),
            cand("n3", "hiragana", "new", None, None),
            cand("v1", "vocabolario", "new", None, Some(("jp_it", 1.0))),
        ];
        let q = build_queue(&candidates, &c);
        assert_eq!(q.reviews_count, 1);
        assert_eq!(q.new_count, 3); // 2 hiragana + 1 vocab
        assert!(q.items.first().unwrap().card_id == "r1");
        assert_eq!(q.new_used.get("hiragana"), Some(&2));
    }

    #[test]
    fn due_reviews_ordered_by_urgency() {
        let now = 1_000_000;
        let c = cfg(now);
        let mut a = cand("a", "hiragana", "review", Some(now - 5_000), None);
        a.stability = 20.0;
        let mut b = cand("b", "hiragana", "review", Some(now - 50_000), None);
        b.stability = 2.0;
        let mut d = cand("d", "hiragana", "review", Some(now - 5_000), None);
        d.stability = 1.0;
        let q = build_queue(&[a, b, d], &c);
        let ids: Vec<_> = q.items.iter().map(|i| i.card_id.as_str()).collect();
        assert_eq!(ids, vec!["b", "d", "a"]);
    }

    #[test]
    fn overdue_recovery_is_graded_not_all_at_once() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.overdue_cutoff_ms = now - 86_400_000;
        c.overdue_recovery_cap = Some(2);
        let candidates: Vec<_> = (0..10)
            .map(|i| cand(&format!("r{i}"), "hiragana", "review", Some(now - 86_400_000 - 100_000 - i * 1000), None))
            .collect();
        let q = build_queue(&candidates, &c);
        assert_eq!(q.reviews_count, 2);
        assert_eq!(q.skipped_overdue, 8);
        assert!(!q.notes.is_empty());
    }

    #[test]
    fn early_study_is_marked_and_does_not_replace_due_cards() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.include_early = true;
        let candidates = vec![
            cand("due", "hiragana", "review", Some(now - 1000), None),
            cand("future", "hiragana", "review", Some(now + 86_400_000), None),
        ];
        let q = build_queue(&candidates, &c);
        assert_eq!(q.items.len(), 2);
        assert!(!q.items[0].was_early);
        assert!(q.items[1].was_early);
        assert_eq!(q.early_count, 1);
    }

    #[test]
    fn free_mode_sets_flag() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.free_mode = true;
        c.include_early = true;
        let candidates = vec![cand("future", "hiragana", "review", Some(now + 1000), None)];
        let q = build_queue(&candidates, &c);
        assert!(q.items[0].free_mode);
        assert!(q.items[0].was_early);
    }

    #[test]
    fn vocab_direction_quota_is_respected() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.new_available.insert("vocabolario".into(), 10);
        let candidates: Vec<_> = (0..10)
            .map(|i| {
                let card = format!("v{i}");
                vec![]
                    .into_iter()
                    .chain(std::iter::once(cand(&card, "vocabolario", "new", None, Some(("jp_it", 0.7)))))
                    .chain(std::iter::once(cand(&card, "vocabolario", "new", None, Some(("it_jp", 0.3)))))
                    .collect::<Vec<_>>()
            })
            .flatten()
            .collect();
        let q = build_queue(&candidates, &c);
        let jp = q.items.iter().filter(|i| i.direction == "jp_it").count();
        let it = q.items.iter().filter(|i| i.direction == "it_jp").count();
        assert_eq!(jp + it, 10);
        assert!(jp > it, "jp={jp} it={it}");
        // nessuna carta nuova duplicata nelle due direzioni nella stessa sessione
        let mut ids: Vec<_> = q.items.iter().map(|i| &i.card_id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 10);
    }

    #[test]
    fn directions_disabled_are_excluded() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.directions_enabled.insert("jp_it".into());
        let candidates = vec![
            cand("v1", "vocabolario", "new", None, Some(("it_jp", 0.3))),
            cand("v2", "vocabolario", "new", None, Some(("jp_it", 0.7))),
        ];
        let mut c2 = c.clone();
        c2.new_available.insert("vocabolario".into(), 5);
        let q = build_queue(&candidates, &c2);
        assert_eq!(q.items.len(), 1);
        assert_eq!(q.items[0].direction, "jp_it");
    }

    #[test]
    fn ineligible_kana_combination_is_skipped() {
        let now = 1_000_000;
        let mut c = cfg(now);
        c.new_available.insert("hiragana".into(), 5);
        let mut combo = cand("combo", "hiragana", "new", None, None);
        combo.card_kind = "kana_combination".into();
        combo.combo_eligible = false;
        let q = build_queue(&[combo], &c);
        assert_eq!(q.items.len(), 0);
    }

    #[test]
    fn requeue_respects_limit() {
        let item = QueueItem {
            card_id: "c".into(),
            deck_slug: "hiragana".into(),
            direction: "default".into(),
            kind: "kana".into(),
            is_new: true,
            was_early: false,
            free_mode: false,
            is_extra: false,
            requeues: 2,
        };
        let next = requeue_item(&item, 3).unwrap();
        assert_eq!(next.requeues, 3);
        assert!(requeue_item(&next, 3).is_none());
    }
}
