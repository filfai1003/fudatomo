use crate::dto::review::{ReviewInput, ReviewOutcome};
use crate::dto::{validate_direction, validate_op_id, validate_rating, Validate};
use crate::engines::session::QueueItem;
use crate::error::ApiResult;
use crate::models::CardProgress;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default, schemars::JsonSchema)]
pub struct SessionState {
    #[serde(default)]
    pub queue: Vec<QueueItem>,
    #[serde(default)]
    pub answered: u32,
    #[serde(default)]
    pub results: Vec<SessionResultSummary>,
    #[serde(default)]
    pub new_used: HashMap<String, u32>,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(default)]
    pub started_at: i64,
    #[serde(default)]
    pub time_limit_ms: Option<i64>,
    #[serde(default)]
    pub day_mode: String,
    /// Fotografia di ciò che c'era prima dell'ultima risposta (un solo livello di «Annulla»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<UndoSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UndoSnapshot {
    pub history_id: String,
    pub card_id: String,
    pub direction: String,
    /// `None` se la carta non aveva ancora progressi.
    pub progress: Option<CardProgress>,
    pub version_after: i64,
    pub queue: Vec<QueueItem>,
    pub new_used: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SessionResultSummary {
    pub card_id: String,
    pub direction: String,
    pub rating: i32,
    pub rating_applied: i32,
    pub correct: bool,
    pub elapsed_ms: i64,
    pub interval_days: f64,
    pub known_before: bool,
    pub is_extra: bool,
    pub was_early: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SessionView {
    pub id: String,
    pub kind: String,
    pub deck_ids: Value,
    pub status: String,
    pub plan: Value,
    pub state: SessionState,
    pub current: Option<QueueItem>,
    pub remaining: usize,
    pub answered: u32,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub updated_at: i64,
    pub version: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resumed: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, schemars::JsonSchema)]
pub struct CreateSessionRequest {
    pub kind: Option<String>,
    #[serde(default)]
    pub deck_slugs: Vec<String>,
    pub mode: Option<String>,
    pub time_limit_minutes: Option<u32>,
    #[serde(default)]
    pub new_extra: u32,
    #[serde(default)]
    pub include_early: bool,
    #[serde(default)]
    pub free_mode: bool,
    pub resume: Option<bool>,
    pub device_id: Option<String>,
}

impl Validate for CreateSessionRequest {
    fn validate(&self) -> ApiResult<()> {
        if self.deck_slugs.len() > 20 {
            return Err(crate::error::ApiError::bad_request(
                "Troppi mazzi in una sola sessione (massimo 20)",
            ));
        }
        for slug in &self.deck_slugs {
            crate::dto::validate_max_len("deck_slug", slug, 64)?;
        }
        if let Some(m) = self.time_limit_minutes {
            if m > 1440 {
                return Err(crate::error::ApiError::bad_request(
                    "time_limit_minutes troppo grande (massimo 1440)",
                ));
            }
        }
        if let Some(dev) = &self.device_id {
            crate::dto::validate_max_len("device_id", dev, 100)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActiveSessionResponse {
    pub session: Option<SessionView>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct AnswerRequest {
    pub op_id: Option<String>,
    pub card_id: String,
    pub direction: Option<String>,
    pub rating: i32,
    #[serde(default)]
    pub elapsed_ms: i64,
    pub reviewed_at: Option<i64>,
    pub writing_input: Option<String>,
    pub device_id: Option<String>,
}

impl Validate for AnswerRequest {
    fn validate(&self) -> ApiResult<()> {
        validate_rating(self.rating)?;
        validate_op_id(&self.op_id)?;
        validate_direction(&self.direction)?;
        if self.card_id.is_empty() {
            return Err(crate::error::ApiError::bad_request("card_id mancante"));
        }
        crate::dto::validate_max_len("card_id", &self.card_id, 100)?;
        if let Some(w) = &self.writing_input {
            crate::dto::validate_max_len("writing_input", w, 200)?;
        }
        if let Some(dev) = &self.device_id {
            crate::dto::validate_max_len("device_id", dev, 100)?;
        }
        Ok(())
    }
}

impl AnswerRequest {
    /// Converte la risposta in [`ReviewInput`] mantenendo i campi della sessione.
    pub fn to_review_input(
        &self,
        op_id: Option<String>,
        card_id: String,
        direction: Option<String>,
        session_id: Option<String>,
        was_early: bool,
        free_mode: bool,
        writing_input: Option<String>,
    ) -> ReviewInput {
        ReviewInput {
            op_id,
            card_id,
            direction,
            rating: self.rating,
            elapsed_ms: self.elapsed_ms,
            reviewed_at: self.reviewed_at,
            session_id,
            device_id: self.device_id.clone(),
            was_early,
            free_mode,
            base_version: None,
            writing_input,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AnswerSessionSummary {
    pub id: String,
    pub status: String,
    pub remaining: usize,
    pub answered: u32,
    pub plan: Value,
    pub results: Vec<SessionResultSummary>,
    pub notes: Vec<String>,
    pub started_at: i64,
    pub time_limit_ms: Option<i64>,
}

/// La risposta di `/answer` usa `SessionView` per il ramo idempotente e un
/// riepilogo ridotto nel ramo normale: l'enum untagged preserva esattamente
/// entrambe le forme JSON esistenti.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum AnswerSession {
    Full(SessionView),
    Summary(AnswerSessionSummary),
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AnswerResponse {
    pub outcome: ReviewOutcome,
    pub next: Option<QueueItem>,
    pub finished: bool,
    pub progress: Option<CardProgress>,
    pub session: AnswerSession,
}
