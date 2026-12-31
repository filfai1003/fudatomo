# Database di Fudatomo

- **SQLite** per l'installazione locale/offline (`backend/migrations/sqlite/`): file `backend/data/fudatomo.db`.
- **PostgreSQL** per il server (`backend/migrations/postgres/`): stesse tabelle, stessi nomi di colonna, tipi `BIGINT` per interi/booleani e `DOUBLE PRECISION` per i decimali. La migrazione PostgreSQL è generata dallo stesso schema SQLite sostituendo i tipi, così le query applicative sono identiche. Le repository scrivono un unico SQL con segnaposto `?`: `db::sql()` li converte in `$1, $2, …` quando il dialetto attivo è PostgreSQL (`sqlx::Any` non traduce i segnaposto da solo) e il runner applica le migrazioni istruzione per istruzione nella stessa transazione. La modalità PostgreSQL è stata verificata a runtime con l'intero flusso API (bootstrap, sessioni, statistiche, piano, impostazioni, sync).

## Convenzioni

- **Identificatori**: UUID testuali generati dall'applicazione (nessuna `SERIAL`/`AUTOINCREMENT`). I contenuti hanno id deterministici leggibili (`deck-hiragana`, `hiragana-あ`, `vocab-001`, `grammar-wa_topic`, `combo-hiragana-きゃ`, `comp-hiragana-き`).
- **Timestamp**: millisecondi epoch (`BIGINT`/`INTEGER`).
- **Booleani**: `0/1` in entrambe le varianti SQL (uniformità con `sqlx::Any`).
- **JSON**: salvato come `TEXT` (validato/serializzato lato Rust con serde).
- **Chiavi esterne** con `ON DELETE CASCADE` su dati personali e contenuti derivati; i contenuti condivisi sono referenziati dai dati personali (`card_progress.card_id → cards.id`).
- **Migrazioni versionate**: tabella `schema_migrations(version TEXT PK, applied_at)`; il runner in `db.rs` applica in transazione le migrazioni non ancora registrate (idempotente).

## Separazione dei dati

| Categoria | Tabelle |
|---|---|
| **Contenuti didattici condivisi** (nessun `user_id`) | `decks`, `cards`, `kana_components`, `kana_combinations`, `vocabulary_directions`, `media_assets`, `card_images`, `audio_assets` |
| **Account e preferenze** | `users`, `auth_sessions`, `devices`, `user_settings`, `session_preferences` |
| **Progressi personali** | `card_progress`, `review_history`, `study_sessions`, `daily_plans`, `adaptive_metrics`, `scheduled_breaks`, `writing_attempts`, `placement_results` |
| **Sincronizzazione e versionamento** | `sync_operations`, `sync_conflicts`, `change_log` |
| **Sistema** | `schema_migrations` |

Tutte le tabelle personali hanno `user_id` con FK a `users`; ogni query filtra per `user_id`.

## Schema dettagliato

### Contenuti

**`decks`** — `id PK`, `slug UNIQUE`, `name`, `description`, `kind` (`kana|vocab|grammar`), `sort_order`, `unlock_rule` (JSON: `{"type":"open"}`, `{"type":"complete_deck","deck":"hiragana","min_base_cards":46,"skippable":true,"message":…}`, `{"type":"learned_cards","deck":"vocabolario","min_cards":10,…}`).

**`cards`** — `id PK`, `deck_id FK`, `kind` (`kana|kana_combination|vocab|grammar`), `front`, `back`, `reading`, `extra` (JSON), `difficulty 1–5`, `tags` (`base|small|sokuon` per i kana; categoria/parte del discorso per gli altri), `sort_order`, `version`, `created_at`. Indice `(deck_id, sort_order)`.
- `extra` per kana: `{category, script, row, component_id}`.
- `extra` per combinazioni: `{category, script, base_char, small_char, base_card_id, small_card_id, base_component_id, small_component_id}`.
- `extra` per vocaboli: `{word, kanji, pos, example_jp, example_it, direction_meta}`.
- `extra` per grammatica: `{rules[], examples[{jp,it}], exception, comparison, level, structure}`.

**`kana_components`** — `id PK`, `script` (`hiragana|katakana`), `char`, `romaji`, `kind` (`base|small|sokuon|diacritic|small_vowel|dakuten|handakuten`), `base_char`, `row`, `card_id FK cards` (NULL per diacritici e vocali piccole, che sono `unlocked_by_default=1`), `unlocked_by_default`, `sort_order`, `UNIQUE(script, char)`.

**`kana_combinations`** — `id PK`, `script`, `base_component_id FK kana_components`, `small_component_id FK kana_components`, `result`, `romaji`, `kind` (`dakuten|handakuten|yoon|foreign`), `card_id FK cards`, `sort_order`, `UNIQUE(script, result)`. Una combinazione è eleggibile quando entrambi i componenti sono disponibili (carta appresa/conosciuta/posizionata oppure `unlocked_by_default`).

**`vocabulary_directions`** — `(card_id, direction)` PK, `direction ∈ {jp_it, it_jp}`.

**`media_assets`**, **`card_images`**, **`audio_assets`** — predisposte per immagini/audio didattici (lazy loading, cache offline gestiti dal frontend). Attualmente popolate solo se si aggiungono asset; l'interfaccia usa illustrazioni SVG native.

### Account e preferenze

**`users`** — `id PK`, `email UNIQUE NULL` (NULL per ospiti), `display_name`, `password_hash NULL` (Argon2), `is_guest`, `onboarding_level`, `mother_tongue`, `created_at`, `updated_at`, `version`.

**`auth_sessions`** — `token_hash PK` (SHA-256 del bearer token), `user_id FK`, `created_at`, `expires_at`, `device_id`.

**`devices`** — `id PK` (UUID dispositivo), `user_id FK`, `name`, `created_at`, `last_seen_at`.

**`user_settings`** — `user_id PK/FK`, `settings` (JSON `UserSettings`), `version`, `updated_at`. Sincronizzata con LWW.

**`session_preferences`** — `user_id PK/FK`, `preferences` (JSON), `version`, `updated_at` (preferenze di sessione persistenti).

### Progressi

**`card_progress`** — `id PK`, `user_id`, `card_id`, `direction` (`default` per kana/grammatica, `jp_it`/`it_jp` per vocaboli), `state` (`new|learning|review|relearning`), `due_at`, `stability`, `difficulty`, `elapsed_days`, `scheduled_days`, `reps`, `lapses`, `review_count`, `last_review_at`, `avg_response_ms`, `known_before` (0/1), `origin` (`new|learned|existing|placement`), `version`, `updated_at`, **`UNIQUE(user_id, card_id, direction)`**. Indice `(user_id, direction, due_at)`.
- Le due direzioni del vocabolario sono righe distinte → progressi indipendenti.
- `origin = existing/placement` indica conoscenza pregressa: non conteggiata come «appresa con Fudatomo».
- `review_count` conta solo le revisioni che hanno aggiornato la pianificazione (esclusi studio anticipato/modalità libera).

**`review_history`** — log append-only: `id PK` (= `op_id` del client, **idempotenza**), `user_id`, `card_id`, `direction`, `session_id`, `rating` (1–4 applicato), `state_before`, `state_after`, `stability_after`, `difficulty_after`, `elapsed_ms`, `scheduled_days`, `reviewed_at`, `was_early`, `free_mode`, `device_id`, `created_at`. Indice `(user_id, reviewed_at)`. Mai modificato né cancellato dalle revisioni.

**`study_sessions`** — `id PK`, `user_id`, `kind` (`single|multi|free`), `deck_ids` (JSON), `status` (`active|paused|completed|abandoned`), `plan` (JSON: capacità, budget, modalità, note, spiegazioni), `state` (JSON: `queue`, `answered`, `results`, `new_used`, `notes`, `started_at`, `time_limit_ms`, `day_mode`), `started_at`, `ended_at`, `updated_at`, `version`, `device_id`. Indice `(user_id, status)`. Persistenza e ripresa dopo chiusura app.

**`daily_plans`** — `id PK`, `user_id`, `date` (YYYY-MM-DD), `new_budget` (JSON per mazzo), `reviews_due`, `capacity`, `decisions` (JSON), `created_at`, `updated_at`, `UNIQUE(user_id, date)`.

**`adaptive_metrics`** — `id PK`, `user_id`, `date`, `capacity`, `accuracy`, `avg_response_ms`, `retention`, `workload`, `consistency`, `metrics` (JSON con punteggi delle componenti), `computed_at`, `UNIQUE(user_id, date)`. Usata anche per la gradualità degli aumenti (storico delle capacity).

**`scheduled_breaks`** — `id PK`, `user_id`, `starts_on`, `ends_on`, `kind` (`light_day|pause|intensive|recovery|limited_time`), `note`, `created_at`.

**`writing_attempts`** — `id PK`, `user_id`, `card_id`, `direction`, `input`, `expected`, `is_correct`, `error_types` (JSON), `diff` (JSON), `created_at`.

**`placement_results`** — `id PK`, `user_id`, `card_id`, `direction`, `correct`, `created_at`.

### Sincronizzazione, versioni, conflitti

**`sync_operations`** — `id PK` (id operazione client), `user_id`, `device_id`, `entity_type`, `entity_id`, `op_type`, `payload` (JSON), `client_timestamp`, `server_timestamp`, `result` (JSON dell'esito). Indice `(user_id, server_timestamp)`. La chiave primaria garantisce l'idempotenza: una seconda richiesta con lo stesso id restituisce `result` con `duplicate: true`.

**`sync_conflicts`** — `id PK`, `user_id`, `entity_type`, `entity_id`, `local_version`, `remote_version`, `resolution` (`rebase_review|server_wins|keep_local|merged`), `details` (JSON), `created_at`, `resolved_at`.

**`change_log`** — `id PK`, `user_id`, `entity_type`, `entity_id`, `version`, `operation` (`review|create|update|delete`), `changed_at`, `device_id`. Indice `(user_id, changed_at)`; alimenta `GET /api/sync/pull?since=`.

## Regole di risoluzione dei conflitti

| Entità | Strategia |
|---|---|
| `review_history` | Append-only + deduplica per `id`. Se una revisione offline si basa su una versione superata del progresso, viene applicata sulla versione più recente e registrato `rebase_review`; lo storico non viene mai perso né duplicato. |
| `card_progress` | Ricostruito dal backend applicando in ordine le revisioni; `version` incrementa a ogni aggiornamento. |
| `user_settings` | Last-write-wins per timestamp; se il client invia con `base_version` obsoleto → conflitto `server_wins`. |
| `study_sessions` | Versionamento ottimistico: una versione inferiore non sovrascrive (`server_wins`). |
| `scheduled_breaks` | Inserimento/cancellazione idempotenti per id. |

## Backup

`GET /api/backup` esporta in JSON tutte le tabelle personali dell'utente; `POST /api/restore` reinserisce i progressi mancanti, importa le revisioni con id non presenti (nessun duplicato) e applica le impostazioni. Il file SQLite può anche essere copiato a caldo con `sqlite3 data/fudatomo.db ".backup backup.db"`; PostgreSQL usa `pg_dump` (vedi `docs/DEPLOY.md`).

## Come aggiungere una migrazione

1. Creare `backend/migrations/sqlite/002_<nome>.sql` e la controparte `backend/migrations/postgres/002_<nome>.sql` (tipi `BIGINT`/`DOUBLE PRECISION` in Postgres).
2. Registrarla negli array `SQLITE_MIGRATIONS` / `POSTGRES_MIGRATIONS` in `backend/src/db.rs`.
3. Al successivo avvio viene applicata in transazione una sola volta e registrata in `schema_migrations`; il test `migrations_are_versioned_and_idempotent` verifica la riesecuzione.
