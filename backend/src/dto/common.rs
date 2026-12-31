use serde::{Deserialize, Serialize};

/// Utente pubblico restituito dall'API (senza hash password né dati interni).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PublicUser {
    pub id: String,
    pub email: Option<String>,
    pub display_name: String,
    pub is_guest: i64,
    pub onboarding_level: String,
    pub mother_tongue: String,
    pub created_at: i64,
}

impl From<&crate::models::User> for PublicUser {
    fn from(user: &crate::models::User) -> Self {
        Self {
            id: user.id.clone(),
            email: user.email.clone(),
            display_name: user.display_name.clone(),
            is_guest: user.is_guest,
            onboarding_level: user.onboarding_level.clone(),
            mother_tongue: user.mother_tongue.clone(),
            created_at: user.created_at,
        }
    }
}

/// Risposta generica `{ "ok": true }`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OkResponse {
    pub ok: bool,
}
