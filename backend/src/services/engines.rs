//! Esposizione dei motori puri: diagnosi kana e verifica scrittura.

use crate::dto::engines::{KanaDiagnoseRequest, WritingCheckRequest};
use crate::engines::kana::{self, KanaDiagnosis};
use crate::engines::writing::{self, WritingResult};
use crate::error::{ApiError, ApiResult};

pub fn kana_diagnose(req: &KanaDiagnoseRequest) -> ApiResult<KanaDiagnosis> {
    let combos = kana::combination_defs();
    let combo = combos
        .iter()
        .find(|c| {
            c.result == req.result
                && req
                    .script
                    .as_deref()
                    .map(|s| s == c.script)
                    .unwrap_or(true)
        })
        .ok_or_else(|| ApiError::not_found("Combinazione kana non trovata"))?;
    Ok(kana::diagnose(combo, &req.given_romaji, &combos))
}

pub fn writing_check(req: &WritingCheckRequest) -> WritingResult {
    let script = req.script.as_deref().unwrap_or("mixed");
    writing::check_writing(&req.expected_forms, &req.input, script)
}
