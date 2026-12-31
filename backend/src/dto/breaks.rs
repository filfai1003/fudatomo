use crate::dto::{valid_date, validate_max_len, Validate};
use crate::error::{ApiError, ApiResult};
use crate::models::ScheduledBreak;
use serde::{Deserialize, Serialize};

/// Tipi di giornata speciale ammessi.
pub const BREAK_KINDS: &[&str] = &["light_day", "pause", "intensive", "recovery", "limited_time"];

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct BreakRequest {
    pub starts_on: String,
    pub ends_on: Option<String>,
    pub kind: String,
    #[serde(default)]
    pub note: String,
}

impl Validate for BreakRequest {
    fn validate(&self) -> ApiResult<()> {
        if !BREAK_KINDS.contains(&self.kind.as_str()) {
            return Err(ApiError::bad_request("Tipo di giornata non valido"));
        }
        let ends = self.ends_on.as_deref().unwrap_or(&self.starts_on);
        if !valid_date(&self.starts_on) || !valid_date(ends) {
            return Err(ApiError::bad_request("Date non valide (formato YYYY-MM-DD)"));
        }
        if ends < self.starts_on.as_str() {
            return Err(ApiError::bad_request("La data di fine precede quella di inizio"));
        }
        validate_max_len("note", &self.note, 2000)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BreaksResponse {
    pub breaks: Vec<ScheduledBreak>,
}

/// Risposta di creazione di una giornata speciale.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BreakResponse {
    pub id: String,
    pub starts_on: String,
    pub ends_on: String,
    pub kind: String,
    pub note: String,
    pub created_at: i64,
}
