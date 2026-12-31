use crate::dto::{validate_max_len, Validate};
use crate::error::{ApiError, ApiResult};
use crate::models::{NewCardOverrides, UserSettings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct OnboardingRequest {
    pub level: Option<String>,
    pub display_name: Option<String>,
    pub mother_tongue: Option<String>,
    pub vocab_direction_mode: Option<String>,
    pub vocab_jp_it_share: Option<u32>,
    pub writing_enabled: Option<bool>,
    pub daily_minutes: Option<u32>,
    pub skip_prerequisites: Option<bool>,
    pub new_cards_per_day: Option<NewCardOverrides>,
    pub adaptive_enabled: Option<bool>,
}

impl Validate for OnboardingRequest {
    fn validate(&self) -> ApiResult<()> {
        if let Some(level) = &self.level {
            if !matches!(
                level.as_str(),
                "absolute_beginner"
                    | "knows_hiragana"
                    | "knows_katakana"
                    | "knows_both"
                    | "knows_some_vocab"
                    | "advanced"
            ) {
                return Err(ApiError::bad_request("Livello di onboarding non valido"));
            }
        }
        if let Some(name) = &self.display_name {
            validate_max_len("display_name", name, 200)?;
        }
        if let Some(mt) = &self.mother_tongue {
            validate_max_len("mother_tongue", mt, 16)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OnboardingResponse {
    pub ok: bool,
    pub level: String,
    pub marked_prior_knowledge: usize,
    pub skip_prerequisites: bool,
    pub settings: UserSettings,
}
