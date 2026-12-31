//! DTO di richiesta e risposta dell'API REST.
//!
//! I DTO di richiesta implementano [`Validate`] con validazione esplicita
//! (rating, direzioni, date, lunghezze, limiti di batch) e restituiscono
//! l'errore centrale [`crate::error::ApiError`]. Tutti i DTO espongono
//! `schemars::JsonSchema` per generare il contratto JSON usato dal frontend.

pub mod auth;
pub mod backup;
pub mod bootstrap;
pub mod breaks;
pub mod common;
pub mod data;
pub mod engines;
pub mod health;
pub mod onboarding;
pub mod placement;
pub mod plan;
pub mod review;
pub mod sessions;
pub mod settings;
pub mod stats;
pub mod sync;

use crate::error::{ApiError, ApiResult};

/// Validazione esplicita di un payload di richiesta.
pub trait Validate {
    fn validate(&self) -> ApiResult<()>;
}

/// Lunghezza massima di un `op_id` (idempotenza delle operazioni).
pub const MAX_OP_ID_LEN: usize = 100;
/// Numero massimo di operazioni accettate in una richiesta di sync.
pub const MAX_SYNC_BATCH: usize = 500;
/// Numero massimo di risposte di posizionamento in una richiesta.
pub const MAX_PLACEMENT_ANSWERS: usize = 500;

/// Data valida nel formato `YYYY-MM-DD`.
pub fn valid_date(s: &str) -> bool {
    s.len() == 10 && chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}

/// Valida un `op_id` opzionale.
pub fn validate_op_id(op_id: &Option<String>) -> ApiResult<()> {
    if let Some(id) = op_id {
        if id.is_empty() || id.len() > MAX_OP_ID_LEN {
            return Err(ApiError::bad_request("op_id non valido"));
        }
    }
    Ok(())
}

/// Valida la valutazione SRS (1 = Di nuovo, 2 = Difficile, 3 = Bene, 4 = Facile).
pub fn validate_rating(rating: i32) -> ApiResult<()> {
    if !(1..=4).contains(&rating) {
        return Err(ApiError::bad_request(
            "Valutazione non valida: usare 1 (Di nuovo), 2 (Difficile), 3 (Bene), 4 (Facile)",
        ));
    }
    Ok(())
}

/// Valida la direzione di studio, se presente.
pub fn validate_direction(direction: &Option<String>) -> ApiResult<()> {
    if let Some(d) = direction {
        if !matches!(d.as_str(), "default" | "jp_it" | "it_jp") {
            return Err(ApiError::bad_request(format!("Direzione non valida: {d}")));
        }
    }
    Ok(())
}

/// Valida che una stringa non superi una lunghezza massima.
pub fn validate_max_len(field: &str, value: &str, max: usize) -> ApiResult<()> {
    if value.chars().count() > max {
        return Err(ApiError::bad_request(format!("{field} troppo lungo (massimo {max} caratteri)")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::breaks::BreakRequest;
    use crate::dto::engines::WritingCheckRequest;
    use crate::dto::review::ReviewInput;
    use crate::dto::sessions::AnswerRequest;
    use crate::dto::sync::{PushRequest, ResolveRequest, SyncOperation};
    use serde_json::json;

    fn review(rating: i32, direction: Option<&str>) -> ReviewInput {
        ReviewInput {
            op_id: Some("op-1".into()),
            card_id: "vocab-001".into(),
            direction: direction.map(|s| s.to_string()),
            rating,
            elapsed_ms: 1000,
            reviewed_at: None,
            session_id: None,
            device_id: None,
            was_early: false,
            free_mode: false,
            base_version: None,
            writing_input: None,
        }
    }

    #[test]
    fn review_rejects_rating_out_of_range() {
        assert!(review(1, None).validate().is_ok());
        assert!(review(4, None).validate().is_ok());
        let err = review(5, None).validate().unwrap_err();
        assert_eq!(err.status(), axum::http::StatusCode::BAD_REQUEST);
        assert!(err.to_string().contains("Valutazione non valida"));
        assert!(review(0, None).validate().is_err());
    }

    #[test]
    fn review_rejects_invalid_direction() {
        assert!(review(3, Some("jp_it")).validate().is_ok());
        assert!(review(3, Some("it_jp")).validate().is_ok());
        assert!(review(3, Some("default")).validate().is_ok());
        let err = review(3, Some("sideways")).validate().unwrap_err();
        assert!(err.to_string().contains("Direzione non valida"));
    }

    #[test]
    fn review_rejects_oversized_op_id() {
        let mut r = review(3, None);
        r.op_id = Some("x".repeat(MAX_OP_ID_LEN + 1));
        assert!(r.validate().is_err());
    }

    #[test]
    fn answer_request_validates_rating_and_direction() {
        let ok = AnswerRequest {
            op_id: None,
            card_id: "hiragana-あ".into(),
            direction: Some("default".into()),
            rating: 4,
            elapsed_ms: 0,
            reviewed_at: None,
            writing_input: None,
            device_id: None,
        };
        assert!(ok.validate().is_ok());
        let mut bad_rating = ok.clone();
        bad_rating.rating = 9;
        assert!(bad_rating.validate().is_err());
        let mut bad_dir = ok;
        bad_dir.direction = Some("nope".into());
        assert!(bad_dir.validate().is_err());
    }

    #[test]
    fn sync_push_rejects_oversized_batch() {
        let op = SyncOperation {
            id: "op".into(),
            entity_type: "break".into(),
            entity_id: "b".into(),
            op_type: "break.delete".into(),
            payload: json!({}),
            client_timestamp: 0,
            base_version: None,
            device_id: String::new(),
        };
        let ok = PushRequest {
            device_id: "dev".into(),
            operations: vec![op.clone(); MAX_SYNC_BATCH],
        };
        assert!(ok.validate().is_ok());
        let too_many = PushRequest {
            device_id: "dev".into(),
            operations: vec![op; MAX_SYNC_BATCH + 1],
        };
        assert!(too_many.validate().is_err());
    }

    #[test]
    fn break_request_validates_kind_and_dates() {
        let valid = BreakRequest {
            starts_on: "2025-01-10".into(),
            ends_on: Some("2025-01-12".into()),
            kind: "light_day".into(),
            note: String::new(),
        };
        assert!(valid.validate().is_ok());
        let bad_kind = BreakRequest {
            kind: "holiday".into(),
            ..valid.clone()
        };
        assert!(bad_kind.validate().is_err());
        let bad_date = BreakRequest {
            starts_on: "10/01/2025".into(),
            ends_on: None,
            kind: "pause".into(),
            note: String::new(),
        };
        assert!(bad_date.validate().is_err());
        let reversed = BreakRequest {
            starts_on: "2025-01-12".into(),
            ends_on: Some("2025-01-10".into()),
            kind: "pause".into(),
            note: String::new(),
        };
        assert!(reversed.validate().is_err());
    }

    #[test]
    fn writing_check_requires_expected_forms() {
        let empty = WritingCheckRequest {
            expected_forms: vec![],
            input: "gakkou".into(),
            script: None,
        };
        assert!(empty.validate().is_err());
        let ok = WritingCheckRequest {
            expected_forms: vec!["学校".into()],
            input: "gakkou".into(),
            script: Some("mixed".into()),
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn resolve_rejects_unknown_resolution() {
        assert!(ResolveRequest { resolution: "merged".into() }.validate().is_ok());
        assert!(ResolveRequest { resolution: "magic".into() }.validate().is_err());
    }

    #[test]
    fn op_id_and_max_length_helpers() {
        assert!(validate_op_id(&Some(String::new())).is_err());
        assert!(validate_op_id(&None).is_ok());
        assert!(validate_max_len("field", "abc", 3).is_ok());
        assert!(validate_max_len("field", "abcd", 3).is_err());
        assert!(valid_date("2025-12-31"));
        assert!(!valid_date("2025-13-01"));
    }
}
