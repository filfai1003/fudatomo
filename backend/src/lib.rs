//! Fudatomo backend library.
//!
//! Architettura a strati:
//! `routes -> middleware -> handlers -> services -> repositories -> database`.
//!
//! - [`routes`] — costruzione del router HTTP.
//! - [`middleware`] — estrazione dell'utente autenticato, CORS, tracing.
//! - [`handlers`] — handler HTTP sottili (validazione DTO + chiamata servizi).
//! - [`dto`] — DTO di richiesta/risposta validati e con JSON Schema.
//! - [`services`] — regole di business e transazioni.
//! - [`repositories`] — tutto l'SQL (SQLite/PostgreSQL via sqlx Any).
//! - [`engines`] — motori puri indipendenti da HTTP/database: Memory Engine
//!   (FSRS), Load Engine, Session Engine, kana, writing, known word.
//! - [`models`] — strutture di dominio e [`models::Role`].
//! - [`error`] — tipo d'errore centrale con mapping HTTP/JSON uniforme.
//! - [`config`], [`db`] — configurazione e accesso al database/migrazioni.

pub mod config;
pub mod db;
pub mod dto;
pub mod engines;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;

pub use config::{Config, Dialect};
pub use error::{ApiError, ApiResult};
