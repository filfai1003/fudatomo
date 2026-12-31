//! Handler HTTP sottili: estrazione/validazione dei DTO, chiamata ai servizi e
//! mappatura delle risposte. Nessun SQL e nessuna regola di business qui.

pub mod auth;
pub mod backup;
pub mod bootstrap;
pub mod breaks;
pub mod data;
pub mod engines;
pub mod health;
pub mod onboarding;
pub mod placement;
pub mod plan;
pub mod sessions;
pub mod settings;
pub mod stats;
pub mod sync;
