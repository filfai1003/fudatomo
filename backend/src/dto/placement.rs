use crate::dto::{validate_max_len, Validate, MAX_PLACEMENT_ANSWERS};
use crate::error::{ApiError, ApiResult};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PlacementSampleQuery {
    pub level: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PlacementSubmitRequest {
    pub answers: Vec<PlacementAnswer>,
}

impl Validate for PlacementSubmitRequest {
    fn validate(&self) -> ApiResult<()> {
        if self.answers.len() > MAX_PLACEMENT_ANSWERS {
            return Err(ApiError::bad_request(format!(
                "Troppe risposte in una sola richiesta (massimo {MAX_PLACEMENT_ANSWERS})"
            )));
        }
        for a in &self.answers {
            if a.card_id.is_empty() {
                return Err(ApiError::bad_request("card_id mancante"));
            }
            validate_max_len("card_id", &a.card_id, 100)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PlacementAnswer {
    pub card_id: String,
    pub direction: Option<String>,
    pub correct: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlacementItem {
    pub card_id: String,
    pub deck_slug: String,
    pub kind: String,
    pub direction: String,
    pub front: String,
    pub back: String,
    pub reading: String,
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlacementSampleResponse {
    pub items: Vec<PlacementItem>,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlacementDeckResult {
    pub slug: String,
    pub correct: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlacementSubmitResponse {
    pub total: usize,
    pub correct: usize,
    pub marked_as_known: usize,
    pub by_deck: Vec<PlacementDeckResult>,
    pub note: String,
}
