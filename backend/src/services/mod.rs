//! Servizi: regole di business e orchestrazione delle transazioni.
//!
//! I servizi chiamano i repository (unico posto con SQL) e i motori puri in
//! [`crate::engines`]; non contengono stringhe SQL. Le regole di visibilità
//! sono applicate qui e nei repository: ogni operazione è limitata ai dati
//! dell'utente autenticato (`user_id`).

pub mod auth;
pub mod backup;
pub mod bootstrap;
pub mod breaks;
pub mod content;
pub mod data;
pub mod deck;
pub mod engines;
pub mod onboarding;
pub mod placement;
pub mod review;
pub mod seed;
pub mod session;
pub mod settings;
pub mod stats;
pub mod sync;

/// Giorni di stabilità oltre i quali una carta è considerata matura.
pub const MATURE_DAYS: f64 = 21.0;
