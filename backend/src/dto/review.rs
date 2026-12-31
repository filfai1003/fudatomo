use crate::dto::{validate_direction, validate_op_id, validate_rating, Validate};
use crate::engines::known_word::KnownWordDecision;
use crate::engines::writing::WritingResult;
use crate::error::{ApiError, ApiResult};
use serde::{Deserialize, Serialize};

/// Input di applicazione di una revisione (sessioni, sync, backup).
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct ReviewInput {
    pub op_id: Option<String>,
    pub card_id: String,
    pub direction: Option<String>,
    pub rating: i32,
    #[serde(default)]
    pub elapsed_ms: i64,
    pub reviewed_at: Option<i64>,
    pub session_id: Option<String>,
    pub device_id: Option<String>,
    #[serde(default)]
    pub was_early: bool,
    #[serde(default)]
    pub free_mode: bool,
    pub base_version: Option<i64>,
    /// Risposta digitata in modalità scrittura (solo direzione it→jp o kana).
    pub writing_input: Option<String>,
}

impl Validate for ReviewInput {
    fn validate(&self) -> ApiResult<()> {
        validate_rating(self.rating)?;
        validate_op_id(&self.op_id)?;
        validate_direction(&self.direction)?;
        if self.card_id.is_empty() {
            return Err(ApiError::bad_request("card_id mancante"));
        }
        crate::dto::validate_max_len("card_id", &self.card_id, 100)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReviewOutcome {
    pub history_id: String,
    pub duplicate: bool,
    pub card_id: String,
    pub direction: String,
    pub rating: i32,
    pub rating_applied: i32,
    pub state_before: String,
    pub state_after: String,
    pub stage_after: String,
    pub due_at: Option<i64>,
    pub interval_days: f64,
    pub stability: f64,
    pub difficulty: f64,
    pub known_word: KnownWordDecision,
    pub budget_refund: bool,
    pub writing: Option<WritingResult>,
    pub conflict: bool,
    pub progress_version: i64,
    pub explanation_it: String,
}
