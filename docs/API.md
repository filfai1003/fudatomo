# API REST di Fudatomo

Base URL: `http://<host>:<port>/api` (in sviluppo Vite fa proxy di `/api` verso `127.0.0.1:8080`).

- Formato: JSON (`Content-Type: application/json`).
- Autenticazione: `Authorization: Bearer <token>` su tutti gli endpoint tranne `/health`, `/auth/register`, `/auth/login`, `/auth/guest` e i due endpoint motori statistici (`/engines/*` sono pubblici e senza stato).
- Errori: formato uniforme
  ```json
  { "error": { "code": "bad_request", "message": "Descrizione in italiano" } }
  ```
  Codici HTTP usati: 400 `bad_request`, 401 `unauthorized`, 403 `forbidden`, 404 `not_found`, 409 `conflict`, 500 `internal_error`.
- Timestamp: millisecondi epoch (interi). Booleani: `true/false` nelle risposte JSON (0/1 nel DB).

---

## 1. Salute

### `GET /api/health`
Risposta 200:
```json
{ "status": "ok", "service": "fudatomo", "version": "0.1.0", "dialect": "sqlite", "database": true }
```

## 2. Autenticazione

### `POST /api/auth/register`
Body: `{ "email": "mario@example.com", "password": "almeno8caratteri", "display_name": "Mario", "device_id": "uuid?" }`
Risposta 200: `{ "token": "…", "user": { "id", "email", "display_name", "is_guest": 0, "onboarding_level", "mother_tongue", "created_at" } }`
Errori: 400 (email/password non validi), 409 (email già registrata).
Con `Authorization: Bearer <token di un ospite>` l’account ospite diventa registrato e conserva id, progressi e impostazioni; il token ospite viene revocato.

### `POST /api/auth/login`
Body: `{ "email", "password", "device_id"? }` → 200 `{ token, user }`; 401 se credenziali errate.

### `POST /api/auth/guest`
Crea un account locale ospite (senza email/password), usato dalla modalità locale/offline.
Body: `{ "display_name"?: "Studente", "device_id"?: "uuid" }` → 200 `{ token, user }`.

### `POST /api/auth/logout`
Richiede token. Elimina la sessione corrente. → `{ "ok": true }`.

### `GET /api/auth/me`
Richiede token. → `{ "user": {…}, "settings": {…} }`.

## 3. Stato applicativo

### `GET /api/bootstrap`
Restituisce tutto il necessario per l'app (e viene salvato nella cache offline IndexedDB):
```json
{
  "server_time": 1700000000000,
  "user": { … },
  "settings": { … UserSettings … },
  "decks": [ { "id", "slug", "name", "description", "kind", "sort_order", "unlock_rule",
               "unlocked": true, "unlock_reason": "",
               "counts": { "total_cards", "base_cards", "learned_new", "known_existing", "placement",
                           "new_learned_total", "due", "matured", "combinations_unlocked", "combinations_total" } } ],
  "cards": [ { "id": "hiragana-あ", "deck_id", "kind", "front", "back", "reading", "extra": "{json string}", "difficulty", "tags", "sort_order", "version", "created_at" } ],
  "progress": [ CardProgress … ],
  "active_session": SessionView | null,
  "plan": { "date", "capacity": CapacityResult, "band", "band_label", "budget": BudgetPlan,
            "day_mode", "new_used_today": { "hiragana": 2 }, "explanations": [EngineDecision], "decisions": [EngineDecision] },
  "stats": { "total_reviews", "accuracy", "retention", "avg_response_ms", "avg_stability", "matured_ratio",
             "reviews_today", "due_today", "overdue", "new_learned", "known_existing", "active_days_7", "active_days_14" },
  "kana_combinations": [ { "id": "combo-hiragana-きゃ", "script", "base_component_id", "small_component_id", "result", "romaji", "card_id", "sort_order" } ],
  "kana_components": [ { "id": "comp-hiragana-き", "script", "char", "romaji", "kind", "card_id", "unlocked_by_default" } ],
  "breaks": [ ScheduledBreak … ]
}
```
`CardProgress`: `{ id, user_id, card_id, direction, state, due_at, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, review_count, last_review_at, avg_response_ms, known_before, origin, version, updated_at }`.
`origin`: `new | learned | existing | placement`. `state`: `new | learning | review | relearning` (matura = `review` con `stability ≥ 21`).
`CapacityResult`: `{ capacity, band, accuracy_score, speed_score, retention_score, workload_score, consistency_score, review_capacity, overdue_recovery_cap, pressure, explanations }`; `band`: `overload | moderate | optimal | high_headroom`.
`BudgetPlan`: `{ decks: [{ slug, base, budget, multiplier, reason }], decisions, day_mode, reviews_first, multiplier }`.

### `GET /api/settings` → 200 `UserSettings`
```json
{
  "mother_tongue": "it", "vocab_direction_mode": "jp_it", "vocab_jp_it_share": 70,
  "writing_enabled": false, "writing_decks": ["vocabolario"], "daily_minutes": 15,
  "new_cards_per_day": { "hiragana": 5, "katakana": 5, "vocabolario": 5, "grammatica": 1 },
  "notifications_enabled": false, "sync_enabled": true, "offline_mode": true,
  "theme": "fudatomo", "reduce_motion": false, "large_text": false, "show_furigana": true,
  "skip_prerequisites": false, "adaptive_enabled": true, "session_mode": "standard"
}
```

### `PUT /api/settings`
Body: campi di `UserSettings` + `base_version?`. I valori vengono normalizzati lato server (clamp, enum ammessi).
Risposta: `{ "settings": {…}, "version": 3, "conflict": false }`. Se `base_version` non coincide con la versione corrente, viene registrato un conflitto `server_wins` e la risposta ha `conflict: true`.

### `POST /api/onboarding`
Body:
```json
{ "level": "absolute_beginner|knows_hiragana|knows_katakana|knows_both|knows_some_vocab|advanced",
  "display_name"?: "…", "mother_tongue"?: "it", "vocab_direction_mode"?: "jp_it", "vocab_jp_it_share"?: 70,
  "writing_enabled"?: false, "daily_minutes"?: 15, "skip_prerequisites"?: false,
  "new_cards_per_day"?: {…}, "adaptive_enabled"?: true }
```
Imposta il livello, aggiorna le impostazioni e marca le conoscenze dichiarate come `origin = existing` (verifica futura, nessun conteggio come appreso).
Risposta: `{ "ok": true, "level", "marked_prior_knowledge": 46, "skip_prerequisites": false, "settings": {…} }`.

### `GET /api/placement/sample?level=knows_both`
Restituisce fino a 26 carte campione: `{ "items": [ { "card_id", "deck_slug", "kind", "direction", "front", "back", "reading", "extra" } ], "total": 26 }`.

### `POST /api/placement/submit`
Body: `{ "answers": [ { "card_id": "hiragana-あ", "direction": "default", "correct": true } ] }`
Le risposte corrette creano progressi `origin = placement`, `known_before = 1`, stato `review`, verifica programmata (stabilità 3 + 3·difficoltà giorni).
Risposta: `{ "total", "correct", "marked_as_known", "by_deck": [{ "slug", "correct", "total" }], "note": "…" }`.

### `GET /api/plan?days=7`
Piano di studio: `{ "date", "capacity", "band_label", "days": [ { "date", "weekday", "day_mode", "breaking", "new_budget": {"hiragana": 5, …}, "reviews_estimated", "load_minutes", "suggested_light_day" } ], "decisions", "explanations", "day_mode", "reviews_due", "overdue", "budget" }`.

### `GET /api/stats`
```json
{
  "capacity": CapacityResult,
  "summary": { "total_reviews", "accuracy", "retention", "avg_response_ms", "avg_stability", "median_stability",
               "matured_ratio", "reviews_today", "time_today_ms", "total_study_time_ms", "new_learned",
               "known_existing", "due_today", "overdue", "vocabulary_matured" },
  "streak": { "current", "longest", "active_days_7", "active_days_14", "weekly_frequency", "consistency_score", "note" },
  "daily": [ { "date", "reviews", "correct", "accuracy", "time_ms", "new_learned" } ],   // ultimi 30 giorni
  "decks": { "hiragana": { "slug", "total", "new", "learning", "review", "relearning", "mature", "learned_new", "known_existing", "placement" } },
  "stages": { "new", "learning", "consolidating", "mature", "relearning" },
  "ratings": { "again", "hard", "good", "easy" },
  "difficulty_distribution": [ { "label", "count" } ],
  "adaptive_metrics": [ { "date", "capacity", "accuracy", "avg_response_ms", "retention", "workload", "consistency" } ]
}
```
Aggiorna anche `adaptive_metrics` e `daily_plans` del giorno.

### `GET /api/progress`
Sottoinsieme di `/stats` orientato ai progressi: `{ daily, decks, stages, streak, summary, capacity }`.

## 4. Sessioni di studio

### `POST /api/sessions`
Body:
```json
{ "deck_slugs": ["hiragana"], "kind"?: "single|multi", "mode"?: "standard|light|intensive|pause",
  "time_limit_minutes"?: 15, "new_extra"?: 0, "include_early"?: false, "free_mode"?: false,
  "resume"?: true, "device_id"?: "uuid" }
```
- Con `resume` true (default) restituisce la sessione attiva/in pausa più recente se esiste (`"resumed": true`).
- Rifiuta mazzi bloccati (li esclude con una nota); 400 se nessun mazzo disponibile.
- Restituisce `SessionView`:
```json
{ "id": "uuid", "kind", "deck_ids", "status": "active|paused|completed|abandoned",
  "plan": { "capacity", "band", "review_capacity", "overdue_recovery_cap", "budget", "day_mode", "time_limit_ms",
            "new_extra", "reviews_planned", "new_planned", "early_count", "notes", "explanations", "decisions" },
  "state": { "queue": [QueueItem], "answered": 0, "results": [], "new_used": {}, "notes": [], "started_at", "time_limit_ms", "day_mode" },
  "current": QueueItem | null, "remaining": 5, "answered": 0, "started_at", "ended_at", "updated_at", "version" }
```
`QueueItem`: `{ card_id, deck_slug, direction, kind, is_new, was_early, free_mode, is_extra, requeues }`.

### `GET /api/sessions/active`
→ `{ "session": SessionView | null }` (ultima sessione `active`/`paused`).

### `POST /api/sessions/{id}/answer`
Body:
```json
{ "op_id": "uuid (idempotente)", "card_id": "hiragana-あ", "direction"?: "jp_it|it_jp",
  "rating": 1, "elapsed_ms": 1500, "reviewed_at"?: 1700000000000,
  "writing_input"?: "きゃ", "device_id"?: "uuid" }
```
- `rating`: 1 Di nuovo, 2 Difficile, 3 Bene, 4 Facile.
- Se `op_id` è già stato registrato, restituisce l'esito precedente (`duplicate: true`) senza avanzare la coda.
- 409 se la carta non corrisponde alla carta corrente della sessione.
Risposta 200:
```json
{ "outcome": ReviewOutcome, "next": QueueItem | null, "finished": false,
  "progress": CardProgress | null,
  "session": { "id", "status", "remaining", "answered", "plan", "results", "notes", "started_at", "time_limit_ms" } }
```
`ReviewOutcome`:
```json
{ "history_id", "duplicate", "card_id", "direction", "rating", "rating_applied",
  "state_before", "state_after", "stage_after", "due_at", "interval_days", "stability", "difficulty",
  "known_word": { "known_before", "consolidate", "consume_new_budget", "count_as_learned", "schedule_verification", "explanation_it" },
  "budget_refund", "writing": WritingResult | null, "conflict", "progress_version", "explanation_it" }
```
`WritingResult`: `{ correct, normalized_input, converted_kana, expected, error_types, error_labels, diff: { missing, extra, wrong:[{expected,got}] }, orthographic_only, semantic_preserved, matched_variant, explanation_it }`.

### `POST /api/sessions/{id}/undo`
Annulla l’ultima risposta (un solo livello): ripristina progressi, storico, tentativo di scrittura e coda, e restituisce `SessionView`. 409 se non c’è nulla da annullare, se la sessione è stata chiusa o se la carta è stata ripassata altrove.

### `POST /api/sessions/{id}/pause` · `/resume` · `/finish` · `/abandon`
Cambiano lo stato della sessione (`paused`, `active`, `completed`, `abandoned`) e restituiscono `SessionView`. I progressi già risposti restano salvati.

## 5. Sincronizzazione

### `POST /api/sync/push`
Body:
```json
{ "device_id": "uuid",
  "operations": [
    { "id": "uuid", "entity_type": "review|settings|session|writing|break",
      "entity_id": "card_id | user | session_id | attempt_id | break_id",
      "op_type": "review.create|settings.update|session.upsert|writing.create|break.create|break.delete",
      "payload": { }, "client_timestamp": 1700000000000, "base_version": 2, "device_id": "uuid" } ] }
```
Massimo 500 operazioni per richiesta. Risposta:
```json
{ "results": [ { "op_id", "entity_type", "entity_id", "applied", "duplicate", "conflict", "result": {…} } ],
  "applied": 1, "duplicates": 0, "conflicts": 0, "server_time": 1700000000123 }
```
Payload principali:
- `review.create`: `{ card_id, direction?, rating, elapsed_ms, reviewed_at?, was_early?, free_mode?, writing_input?, base_version? }` → applica `apply_review` idempotente; `result` = `ReviewOutcome`. Se `base_version` ≠ versione del progresso → conflitto `rebase_review` registrato, revisione applicata, storico preservato.
- `settings.update`: `{ settings: UserSettings, updated_at: ts }` → LWW: se più recente della versione server aggiorna, altrimenti conflitto `server_wins` e `result.settings` = impostazioni correnti.
- `session.upsert`: `{ kind, deck_ids, status, plan, state, started_at, ended_at, version }` → versionamento ottimistico (`entity_id` = id sessione).
- `writing.create`: `{ card_id, direction, input, expected, is_correct, error_types, diff, created_at }`.
- `break.create` / `break.delete`: `{ starts_on, ends_on, kind, note }`.

Un'operazione non valida non blocca le altre: nel suo `result` compare `{ "error": "…", "code": "…" }`.

### `GET /api/sync/pull?since=<timestamp>&limit=500`
→ `{ "changes": [ { "id", "entity_type", "entity_id", "version", "operation", "changed_at" } ], "server_time", "next_since", "has_more" }` dal `change_log`.

### `GET /api/sync/conflicts`
→ `{ "conflicts": [ { "id", "entity_type", "entity_id", "local_version", "remote_version", "resolution", "details", "created_at", "resolved_at" } ] }` (ultimi 100).

### `POST /api/sync/conflicts/{id}/resolve`
Body: `{ "resolution": "keep_server|keep_local|rebase_review|merged" }` → `{ "ok": true, "resolution" }`.

## 6. Pause e giornate speciali

- `GET /api/breaks` → `{ "breaks": [ScheduledBreak] }`
- `POST /api/breaks` body `{ "starts_on": "2026-01-10", "ends_on"?: "2026-01-12", "kind": "light_day|pause|intensive|recovery|limited_time", "note"?: "…" }` → 200 `ScheduledBreak`; 400 per date o tipo non validi.
- `DELETE /api/breaks/{id}` → `{ "ok": true }`; 404 se non trovata.

## 7. Motori esposti

### `POST /api/engines/kana/diagnose`
Body: `{ "result": "きゃ", "given_romaji": "ki", "script"?: "hiragana" }`
→ `{ "correct": false, "error_kind": "small_kana", "responsible_component": "small", "expected_romaji": "kya", "given_romaji": "ki", "explanation_it": "…", "review_targets": ["hiragana-ゃ", "hiragana-きゃ"] }`. 404 se la combinazione non esiste.

### `POST /api/engines/writing/check`
Body: `{ "expected_forms": ["学校", "がっこう"], "input": "gakou", "script"?: "mixed|hiragana|katakana" }`
→ `WritingResult` (vedi sopra).

## 8. Backup e ripristino

- `GET /api/backup` → JSON `{ "format": "fudatomo-backup", "format_version": 1, "exported_at", "user", "settings", "progress", "review_history", "study_sessions", "daily_plans", "adaptive_metrics", "scheduled_breaks", "writing_attempts" }`.
- `POST /api/restore` body = backup JSON → `{ "restored": true, "progress_seen": n, "reviews_imported": m }`. Le revisioni con id già presenti non vengono duplicate; i progressi mancanti vengono inseriti; le impostazioni vengono applicate.

## 8 bis. Elimina tutti i dati

### `POST /api/account/wipe`
Richiede token. Body: `{ "confirm": "ELIMINA" }` (maiuscole/minuscole indifferenti; 400 se il testo non corrisponde).
Elimina in modo definitivo tutti i dati personali dell'utente autenticato:

- **Account ospite** (`is_guest = 1`): viene eliminato l'intero account (cascade su progressi, storico, sessioni, piani, metriche, pause, tentativi di scrittura, posizionamento, sincronizzazione, dispositivi, impostazioni e sessioni di autenticazione). Il token diventa non valido.
- **Account registrato**: vengono azzerate tutte le tabelle personali e i dispositivi, le impostazioni tornano ai valori predefiniti e `onboarding_level` torna a `absolute_beginner`. L'account (email/password) e la sessione corrente restano validi; i dati di altri utenti non vengono toccati.

Risposta 200: `{ "ok": true, "account_deleted": false, "wiped": true }`.
Nel frontend (Impostazioni → «Elimina tutti i dati») l'operazione richiede di digitare `ELIMINA` e azzera anche cache IndexedDB, coda offline e sessione locale del browser.

## 9. Note sul versionamento
Non esiste ancora un prefisso `/v1`: il contratto è stabile per la versione 0.1.0 del progetto. Eventuali evoluzioni incompatibili introdurranno `/api/v2` mantenendo `/api` come alias della versione corrente.
