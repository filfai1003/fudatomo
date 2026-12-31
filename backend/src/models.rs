use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct User {
    pub id: String,
    pub email: Option<String>,
    pub display_name: String,
    #[serde(skip_serializing)]
    #[schemars(skip)]
    pub password_hash: Option<String>,
    pub is_guest: i64,
    pub onboarding_level: String,
    pub mother_tongue: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub version: i64,
}

/// Ruolo applicativo derivato da `users.is_guest`.
///
/// Regola di visibilità: ogni utente (ospite o studente) può accedere e
/// modificare esclusivamente i propri dati; non esistono ruoli con accesso ai
/// dati di altri utenti. Le query sono sempre filtrate per `user_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Account locale/ospite senza email né password.
    Guest,
    /// Account registrato con email e password.
    Student,
}

impl User {
    /// Ruolo derivato dal flag `is_guest`.
    pub fn role(&self) -> Role {
        if self.is_guest != 0 {
            Role::Guest
        } else {
            Role::Student
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct Deck {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub kind: String,
    pub sort_order: i64,
    pub unlock_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct Card {
    pub id: String,
    pub deck_id: String,
    pub kind: String,
    pub front: String,
    pub back: String,
    pub reading: String,
    pub extra: String,
    pub difficulty: i64,
    pub tags: String,
    pub sort_order: i64,
    pub version: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct CardProgress {
    pub id: String,
    pub user_id: String,
    pub card_id: String,
    pub direction: String,
    pub state: String,
    pub due_at: Option<i64>,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: f64,
    pub scheduled_days: f64,
    pub reps: i64,
    pub lapses: i64,
    pub review_count: i64,
    pub last_review_at: Option<i64>,
    pub avg_response_ms: i64,
    pub known_before: i64,
    pub origin: String,
    pub version: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct ReviewHistory {
    pub id: String,
    pub user_id: String,
    pub card_id: String,
    pub direction: String,
    pub session_id: Option<String>,
    pub rating: i64,
    pub state_before: String,
    pub state_after: String,
    pub stability_after: f64,
    pub difficulty_after: f64,
    pub elapsed_ms: i64,
    pub scheduled_days: f64,
    pub reviewed_at: i64,
    pub was_early: i64,
    pub free_mode: i64,
    pub device_id: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct StudySession {
    pub id: String,
    pub user_id: String,
    pub kind: String,
    pub deck_ids: String,
    pub status: String,
    pub plan: String,
    pub state: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub updated_at: i64,
    pub version: i64,
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct DailyPlan {
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub new_budget: String,
    pub reviews_due: i64,
    pub capacity: f64,
    pub decisions: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct AdaptiveMetric {
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub capacity: f64,
    pub accuracy: f64,
    pub avg_response_ms: i64,
    pub retention: f64,
    pub workload: f64,
    pub consistency: f64,
    pub metrics: String,
    pub computed_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct ScheduledBreak {
    pub id: String,
    pub user_id: String,
    pub starts_on: String,
    pub ends_on: String,
    pub kind: String,
    pub note: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct KanaComponent {
    pub id: String,
    pub script: String,
    pub char: String,
    pub romaji: String,
    pub kind: String,
    pub base_char: String,
    pub row: String,
    pub card_id: Option<String>,
    pub unlocked_by_default: i64,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct KanaCombination {
    pub id: String,
    pub script: String,
    pub base_component_id: String,
    pub small_component_id: String,
    pub result: String,
    pub romaji: String,
    pub kind: String,
    pub card_id: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, schemars::JsonSchema)]
pub struct WritingAttempt {
    pub id: String,
    pub user_id: String,
    pub card_id: String,
    pub direction: String,
    pub input: String,
    pub expected: String,
    pub is_correct: i64,
    pub error_types: String,
    pub diff: String,
    pub created_at: i64,
}

/// Impostazioni utente (serializzate come JSON in `user_settings.settings`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct UserSettings {
    pub mother_tongue: String,
    /// Direzioni attive per il vocabolario: "jp_it", "it_jp", "both".
    pub vocab_direction_mode: String,
    /// Percentuale di carte presentate in direzione giapponese → italiano (0-100).
    pub vocab_jp_it_share: u32,
    pub writing_enabled: bool,
    pub writing_decks: Vec<String>,
    /// Minuti disponibili al giorno: 5, 10, 15, 30, 45, 60.
    pub daily_minutes: u32,
    pub new_cards_per_day: NewCardOverrides,
    pub notifications_enabled: bool,
    pub sync_enabled: bool,
    pub offline_mode: bool,
    pub theme: String,
    pub reduce_motion: bool,
    pub large_text: bool,
    pub show_furigana: bool,
    pub skip_prerequisites: bool,
    pub adaptive_enabled: bool,
    pub session_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct NewCardOverrides {
    pub hiragana: u32,
    pub katakana: u32,
    pub vocabolario: u32,
    pub grammatica: u32,
}

impl Default for NewCardOverrides {
    fn default() -> Self {
        Self {
            hiragana: 5,
            katakana: 5,
            vocabolario: 5,
            grammatica: 1,
        }
    }
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            mother_tongue: "it".into(),
            vocab_direction_mode: "jp_it".into(),
            vocab_jp_it_share: 70,
            writing_enabled: false,
            writing_decks: vec!["vocabolario".into()],
            daily_minutes: 15,
            new_cards_per_day: NewCardOverrides::default(),
            notifications_enabled: false,
            sync_enabled: true,
            offline_mode: true,
            theme: "fudatomo".into(),
            reduce_motion: false,
            large_text: false,
            show_furigana: true,
            skip_prerequisites: false,
            adaptive_enabled: true,
            session_mode: "standard".into(),
        }
    }
}

impl UserSettings {
    /// Normalizza e valida i valori ricevuti dal client.
    pub fn sanitized(mut self) -> Self {
        if !["jp_it", "it_jp", "both"].contains(&self.vocab_direction_mode.as_str()) {
            self.vocab_direction_mode = "jp_it".into();
        }
        self.vocab_jp_it_share = self.vocab_jp_it_share.clamp(0, 100);
        if !matches!(self.daily_minutes, 5 | 10 | 15 | 30 | 45 | 60) {
            self.daily_minutes = 15;
        }
        self.new_cards_per_day.hiragana = self.new_cards_per_day.hiragana.min(100);
        self.new_cards_per_day.katakana = self.new_cards_per_day.katakana.min(100);
        self.new_cards_per_day.vocabolario = self.new_cards_per_day.vocabolario.min(200);
        self.new_cards_per_day.grammatica = self.new_cards_per_day.grammatica.min(50);
        if !["it", "en", "es", "fr", "de", "pt"].contains(&self.mother_tongue.as_str()) {
            self.mother_tongue = "it".into();
        }
        if !["standard", "light", "intensive", "limited"].contains(&self.session_mode.as_str()) {
            self.session_mode = "standard".into();
        }
        self
    }

    pub fn budget_for(&self, deck_slug: &str) -> u32 {
        match deck_slug {
            "hiragana" => self.new_cards_per_day.hiragana,
            "katakana" => self.new_cards_per_day.katakana,
            "vocabolario" => self.new_cards_per_day.vocabolario,
            "grammatica" => self.new_cards_per_day.grammatica,
            _ => 0,
        }
    }

    /// Direzioni attive per il vocabolario, con quota (percentuale jp→it).
    pub fn vocab_directions(&self) -> Vec<(String, f64)> {
        match self.vocab_direction_mode.as_str() {
            "it_jp" => vec![("it_jp".into(), 0.0)],
            "both" => vec![
                ("jp_it".into(), self.vocab_jp_it_share as f64 / 100.0),
                ("it_jp".into(), 1.0 - self.vocab_jp_it_share as f64 / 100.0),
            ],
            _ => vec![("jp_it".into(), 1.0)],
        }
    }
}
