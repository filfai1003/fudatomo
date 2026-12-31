//! Motori applicativi puri (nessuna dipendenza da HTTP o database).
//!
//! - `memory`: Memory Engine (FSRS).
//! - `load`: Load Engine (Learning Capacity, budget adattivo, recupero).
//! - `session`: Session Engine (coda di studio, direzioni, studio anticipato).
//! - `kana`: combinazioni kana dinamiche e diagnosi degli errori.
//! - `writing`: verifica della scrittura (romaji → kana, diff ortografico).
//! - `known_word`: Known Word Detection.

pub mod kana;
pub mod known_word;
pub mod load;
pub mod memory;
pub mod session;
pub mod writing;
