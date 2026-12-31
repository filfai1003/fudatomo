use crate::dto::{validate_max_len, Validate};
use crate::error::{ApiError, ApiResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct KanaDiagnoseRequest {
    pub result: String,
    pub given_romaji: String,
    pub script: Option<String>,
}

impl Validate for KanaDiagnoseRequest {
    fn validate(&self) -> ApiResult<()> {
        validate_max_len("result", &self.result, 32)?;
        validate_max_len("given_romaji", &self.given_romaji, 64)?;
        if let Some(script) = &self.script {
            if !matches!(script.as_str(), "hiragana" | "katakana" | "mixed") {
                return Err(ApiError::bad_request("Script non valido"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct WritingCheckRequest {
    pub expected_forms: Vec<String>,
    pub input: String,
    pub script: Option<String>,
}

impl Validate for WritingCheckRequest {
    fn validate(&self) -> ApiResult<()> {
        if self.expected_forms.is_empty() {
            return Err(ApiError::bad_request("expected_forms non può essere vuoto"));
        }
        if self.expected_forms.len() > 50 {
            return Err(ApiError::bad_request(
                "Troppe forme attese (massimo 50)",
            ));
        }
        for f in &self.expected_forms {
            validate_max_len("expected_form", f, 200)?;
        }
        validate_max_len("input", &self.input, 200)?;
        if let Some(script) = &self.script {
            if !matches!(script.as_str(), "hiragana" | "katakana" | "mixed") {
                return Err(ApiError::bad_request("Script non valido"));
            }
        }
        Ok(())
    }
}
