use crate::dto::engines::{KanaDiagnoseRequest, WritingCheckRequest};
use crate::dto::Validate;
use crate::engines::kana::KanaDiagnosis;
use crate::engines::writing::WritingResult;
use crate::error::ApiResult;
use crate::services::engines as engines_service;
use axum::Json;

pub async fn kana_diagnose(
    Json(body): Json<KanaDiagnoseRequest>,
) -> ApiResult<Json<KanaDiagnosis>> {
    body.validate()?;
    Ok(Json(engines_service::kana_diagnose(&body)?))
}

pub async fn writing_check(
    Json(body): Json<WritingCheckRequest>,
) -> ApiResult<Json<WritingResult>> {
    body.validate()?;
    Ok(Json(engines_service::writing_check(&body)))
}
