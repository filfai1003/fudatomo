use crate::engines::load::CapacityResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StatsSummaryDto {
    pub total_reviews: i64,
    pub accuracy: f64,
    pub retention: f64,
    pub avg_response_ms: f64,
    pub avg_stability: f64,
    pub median_stability: f64,
    pub matured_ratio: f64,
    pub reviews_today: i64,
    pub time_today_ms: i64,
    pub total_study_time_ms: i64,
    pub new_learned: i64,
    pub known_existing: i64,
    pub due_today: i64,
    pub overdue: i64,
    pub vocabulary_matured: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StreakDto {
    pub current: i64,
    pub longest: i64,
    pub active_days_7: u32,
    pub active_days_14: u32,
    pub weekly_frequency: f64,
    pub consistency_score: f64,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DailyStat {
    pub date: String,
    pub reviews: i64,
    pub correct: i64,
    pub accuracy: f64,
    pub time_ms: i64,
    pub new_learned: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeckStat {
    pub slug: String,
    pub total: i64,
    pub new: i64,
    pub learning: i64,
    pub review: i64,
    pub relearning: i64,
    pub mature: i64,
    pub learned_new: i64,
    pub known_existing: i64,
    pub placement: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StagesDto {
    pub new: i64,
    pub learning: i64,
    pub consolidating: i64,
    pub mature: i64,
    pub relearning: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RatingsDto {
    pub again: i64,
    pub hard: i64,
    pub good: i64,
    pub easy: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DifficultyBucket {
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AdaptiveMetricDto {
    pub date: String,
    pub capacity: f64,
    pub accuracy: f64,
    pub avg_response_ms: i64,
    pub retention: f64,
    pub workload: f64,
    pub consistency: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StatsResponse {
    pub capacity: CapacityResult,
    pub summary: StatsSummaryDto,
    pub streak: StreakDto,
    pub daily: Vec<DailyStat>,
    pub decks: HashMap<String, DeckStat>,
    pub stages: StagesDto,
    pub ratings: RatingsDto,
    pub difficulty_distribution: Vec<DifficultyBucket>,
    pub adaptive_metrics: Vec<AdaptiveMetricDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProgressOverviewResponse {
    pub daily: Vec<DailyStat>,
    pub decks: HashMap<String, DeckStat>,
    pub stages: StagesDto,
    pub streak: StreakDto,
    pub summary: StatsSummaryDto,
    pub capacity: CapacityResult,
}
