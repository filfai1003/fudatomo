use crate::dto::Validate;
use crate::error::ApiResult;
use crate::models::UserSettings;
use serde::{Deserialize, Serialize};

/// Corpo di `PUT /api/settings`: campi di `UserSettings` + `base_version?`.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PutSettingsRequest {
    #[serde(flatten)]
    pub settings: UserSettings,
    pub base_version: Option<i64>,
}

impl Validate for PutSettingsRequest {
    fn validate(&self) -> ApiResult<()> {
        // I valori fuori intervallo vengono normalizzati da `UserSettings::sanitized`.
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SettingsResponse {
    pub settings: UserSettings,
    pub version: i64,
    pub conflict: bool,
}
