use crate::models::{
    AdaptiveMetric, CardProgress, DailyPlan, ReviewHistory, ScheduledBreak, StudySession,
    UserSettings, WritingAttempt,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BackupUser {
    pub id: String,
    pub email: Option<String>,
    pub display_name: String,
    pub onboarding_level: String,
    pub mother_tongue: String,
}

/// Documento esportato da `GET /api/backup`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BackupResponse {
    pub format: String,
    pub format_version: i64,
    pub exported_at: i64,
    pub user: Option<BackupUser>,
    pub settings: UserSettings,
    pub progress: Vec<CardProgress>,
    pub review_history: Vec<ReviewHistory>,
    pub study_sessions: Vec<StudySession>,
    pub daily_plans: Vec<DailyPlan>,
    pub adaptive_metrics: Vec<AdaptiveMetric>,
    pub scheduled_breaks: Vec<ScheduledBreak>,
    pub writing_attempts: Vec<WritingAttempt>,
}

/// Risposta di `POST /api/restore`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RestoreResponse {
    pub restored: bool,
    pub progress_seen: usize,
    pub reviews_imported: usize,
}
