//! Repository: unico punto in cui risiede l'SQL.
//!
//! Ogni funzione riceve un executor sqlx (`&Pool` oppure `&mut *tx`), usa i
//! segnaposto `?` e funziona indifferentemente su SQLite e PostgreSQL
//! (`sqlx::Any`). Le query sui dati personali sono sempre filtrate per
//! `user_id`: un utente non può leggere o modificare dati di altri utenti.

pub mod auth_sessions;
pub mod breaks;
pub mod cards;
pub mod change_log;
pub mod content;
pub mod decks;
pub mod devices;
pub mod kana;
pub mod metrics;
pub mod placement;
pub mod plans;
pub mod progress;
pub mod review_history;
pub mod sessions;
pub mod settings;
pub mod sync_conflicts;
pub mod sync_operations;
pub mod user_data;
pub mod users;
pub mod writing_attempts;

pub use crate::db::Pool;
use sqlx::Any;

/// Transazione SQL generica (SQLite/PostgreSQL via `sqlx::Any`).
pub type Transaction<'a> = sqlx::Transaction<'a, Any>;
