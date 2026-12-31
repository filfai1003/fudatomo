use crate::dto::common::PublicUser;
use crate::dto::sessions::SessionView;
use crate::engines::load::{BudgetPlan, CapacityResult, EngineDecision};
use crate::models::{Card, CardProgress, ScheduledBreak, UserSettings};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeckCounts {
    pub total_cards: usize,
    pub base_cards: usize,
    pub learned_new: usize,
    pub known_existing: usize,
    pub placement: usize,
    pub new_learned_total: usize,
    pub due: usize,
    pub matured: usize,
    pub combinations_unlocked: usize,
    pub combinations_total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeckSummary {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub kind: String,
    pub sort_order: i64,
    pub unlock_rule: Value,
    pub unlocked: bool,
    pub unlock_reason: String,
    pub counts: DeckCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlanInfo {
    pub date: String,
    pub capacity: CapacityResult,
    pub band: String,
    pub band_label: String,
    pub budget: BudgetPlan,
    pub day_mode: String,
    pub new_used_today: HashMap<String, u32>,
    pub explanations: Vec<EngineDecision>,
    pub decisions: Vec<EngineDecision>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BootstrapStats {
    pub total_reviews: i64,
    pub accuracy: f64,
    pub retention: f64,
    pub avg_response_ms: f64,
    pub avg_stability: f64,
    pub matured_ratio: f64,
    pub reviews_today: i64,
    pub due_today: i64,
    pub overdue: i64,
    pub new_learned: i64,
    pub known_existing: i64,
    pub active_days_7: u32,
    pub active_days_14: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct KanaCombinationRow {
    pub id: String,
    pub script: String,
    pub base_component_id: String,
    pub small_component_id: String,
    pub result: String,
    pub romaji: String,
    pub card_id: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct KanaComponentRow {
    pub id: String,
    pub script: String,
    pub char: String,
    pub romaji: String,
    pub kind: String,
    pub card_id: Option<String>,
    pub unlocked_by_default: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BootstrapResponse {
    pub server_time: i64,
    pub user: PublicUser,
    pub settings: UserSettings,
    pub decks: Vec<DeckSummary>,
    pub cards: Vec<Card>,
    pub progress: Vec<CardProgress>,
    pub active_session: Option<SessionView>,
    pub plan: PlanInfo,
    pub stats: BootstrapStats,
    pub kana_combinations: Vec<KanaCombinationRow>,
    pub kana_components: Vec<KanaComponentRow>,
    pub breaks: Vec<ScheduledBreak>,
}
