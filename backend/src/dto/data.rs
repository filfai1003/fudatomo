use crate::dto::Validate;
use crate::error::{ApiError, ApiResult};
use serde::{Deserialize, Serialize};

/// Parola che l'utente deve digitare per confermare l'eliminazione.
pub const WIPE_CONFIRM_WORD: &str = "ELIMINA";

/// Richiesta di `POST /api/account/wipe`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WipeDataRequest {
    /// Deve corrispondere a "ELIMINA" (maiuscole/minuscole indifferenti).
    pub confirm: String,
}

impl Validate for WipeDataRequest {
    fn validate(&self) -> ApiResult<()> {
        if !self.confirm.trim().eq_ignore_ascii_case(WIPE_CONFIRM_WORD) {
            return Err(ApiError::bad_request(
                "Conferma non valida: scrivere ELIMINA per confermare l'eliminazione di tutti i dati",
            ));
        }
        Ok(())
    }
}

/// Risposta di `POST /api/account/wipe`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WipeDataResponse {
    pub ok: bool,
    /// True se anche l'account ospite è stato eliminato (token non più valido).
    pub account_deleted: bool,
    /// True se i dati personali sono stati azzerati.
    pub wiped: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_word_is_required() {
        let ok = WipeDataRequest { confirm: "elimina".into() };
        assert!(ok.validate().is_ok());
        let ok2 = WipeDataRequest { confirm: "  ELIMINA  ".into() };
        assert!(ok2.validate().is_ok());

        for bad in ["", "si", "DELETE", "ELIMINA TUTTO"] {
            let req = WipeDataRequest { confirm: bad.into() };
            assert!(req.validate().is_err(), "atteso errore per {bad:?}");
        }
    }
}
