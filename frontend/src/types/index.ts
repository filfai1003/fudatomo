// Tipi dell'API: punto di ingresso unico per il frontend.
// I tipi base sono generati dai DTO Rust (src/types/generated.ts, via `npm run dto`).
export * from './generated';

import type { BootstrapResponse, NewCardOverrides, UserSettings } from './generated';

// Alias per i nomi usati dal frontend che differiscono dai nomi Rust.
// Il backend Rust serializza sempre tutti i campi delle risposte: i `#[serde(default)]`
// rendono opzionali i campi solo in deserializzazione (nello schema JSON), non in uscita.
// Questi alias riflettono la forma completa effettivamente ricevuta dal frontend.
export type ResolvedNewCardOverrides = Required<NewCardOverrides>;
export type ResolvedUserSettings = Omit<Required<UserSettings>, 'new_cards_per_day'> & {
  new_cards_per_day: ResolvedNewCardOverrides;
};
export type Bootstrap = Omit<BootstrapResponse, 'settings'> & { settings: ResolvedUserSettings };
