# Architettura di Fudatomo

## 1. Confini tra i componenti

```
┌────────────────────────────────────────────────────────────────────────────┐
│  FRONTEND (React + TypeScript, PWA) — unico per web, PWA e app locale      │
│                                                                            │
│  Pagine ──► app/store.ts ──► api/client.ts + api/endpoints.ts ──► HTTP /api/* │
│                  │                                                         │
│                  ├─► api/offline.ts (IndexedDB: cache bootstrap, outbox,    │
│                  │                    sessione locale)                      │
│                  └─► features/study/engine.ts (specchio TS Memory/Session  │
│                                       usato SOLO offline)                   │
└───────────────────────────────┬────────────────────────────────────────────┘
                                │ JSON su HTTP (bearer token)
┌───────────────────────────────▼────────────────────────────────────────────┐
│  BACKEND Rust (axum) — logica autorevole                                   │
│                                                                            │
│  routes → middleware → handlers → services → repositories (database)      │
│      │                                                                     │
│      ├─► engines/memory.rs   Memory Engine (FSRS)                          │
│      ├─► engines/load.rs     Load Engine (Learning Capacity, budget)       │
│      ├─► engines/session.rs  Session Engine (coda di studio)               │
│      ├─► engines/kana.rs     combinazioni kana + diagnosi errori           │
│      ├─► engines/writing.rs  verifica scrittura                            │
│      ├─► engines/known_word.rs Known Word Detection                        │
│      │                                                                     │
│      ├─► services/*          revisioni, statistiche, piano, sessioni, sync │
│      ├─► sync.rs             operazioni idempotenti, conflitti, change_log │
│      └─► content.rs / seed.rs contenuti didattici condivisi               │
│                  │                                                         │
│                  └─► db.rs (sqlx::AnyPool, migrazioni versionate)          │
└───────────────────────────────┬────────────────────────────────────────────┘
                                │
            ┌───────────────────┴────────────────────┐
            ▼                                        ▼
   SQLite (installazione locale)            PostgreSQL (server / multi-dispositivo)
   backend/data/fudatomo.db                 docker compose / server gestito
```

**Regole di confine**

| Dato / logica | Dove vive | Chi è autorevole |
|---|---|---|
| Contenuti didattici (mazzi, carte, kana, combinazioni) | Tabelle condivise nel DB, seed idempotente dal dataset TSV | Database (uguale per tutti gli utenti) |
| Progressi, storico revisioni, sessioni, impostazioni, metriche | Tabelle per utente (`user_id`) | Backend (ricalcola le revisioni) |
| Cache offline | IndexedDB del browser (`fudatomo:bootstrap-cache`, `fudatomo:outbox`, `fudatomo:local-session`) | Solo copia locale; il backend resta la fonte di verità |
| Token di sessione | `localStorage` del browser (bearer) | Backend (`auth_sessions`, hash SHA-256) |
| Password | Mai sul client | Backend (Argon2) |

Il frontend è identico per sito web, PWA installata e modalità locale: l'unica differenza è l'origine dell'API (`/api` sullo stesso server, oppure proxy Vite in sviluppo, oppure `VITE_API_URL`). La "modalità locale con SQLite" è il backend Rust avviato con `FUDATOMO_DB=sqlite` che serve anche il frontend compilato.

## 2. Motori (indipendenti da HTTP e GUI)

Tutti i motori in `backend/src/engines/` sono funzioni pure con test unitari (`cargo test --lib`).

### Memory Engine — `engines/memory.rs`
- FSRS-4.5 con 17 parametri di default; ritenzione desiderata 0.9; intervallo massimo 36500 giorni.
- `retrievability(t, S) = (1 + F·t/S)^(-0.5)` con `F = 0.9^(-2) − 1`.
- `initial_stability(G) = w[G-1]`, `initial_difficulty(G) = w4 − exp(w5·(G−1)) + 1` (clamp 1–10).
- Revisione riuscita: crescita esponenziale della stabilità con penalità Hard (`w15`), bonus Easy (`w16`), fattore `(11 − D)` e `(exp(w10·(1−R)) − 1)`; difficoltà aggiornata con ritorno alla media.
- Errore (Again su carta in review): stabilità di lapsus, mai superiore alla precedente; stato `relearning`; `lapses += 1`.
- Passi di apprendimento: Again 1 min, Hard 10 min; recupero 10 min; laurea a `review` con intervallo derivato dalla stabilità.
- Stati memorizzati: `new`, `learning`, `review`, `relearning`. La fascia **matura** è derivata (`review` con stabilità ≥ 21 giorni); `consolidating` è `review` con stabilità < 21.
- `ScheduleResult` contiene stato, scadenza, stabilità, difficoltà, intervallo, reps, lapses, retrivability.

### Load Engine — `engines/load.rs`
- **Learning Capacity** (0–100): media pesata di accuratezza (28%), ritenzione (27%), carico (23%), velocità (12%), costanza (10%). Senza storico → 80 neutro («in calibrazione»).
- **Pressione** = (scadute oggi + 1.3·arretrate + 1.5·nuove pianificate) / capacità di ripetizione giornaliera (minuti disponibili / tempo medio).
- **Fasce** (configurabili): `<40` sovraccarico, `40–74` moderato, `75–90` ottimale, `>90` margine.
- **Budget nuove carte** per mazzo: moltiplicatore 0.5/0.7 (sovraccarico), 0.8 (moderato), 1.0 (ottimale), 1.15 solo dopo 3 giorni consecutivi >90 (e comunque max +1 carta al giorno per mazzo); giornata leggera ×0.5, intensiva ×1.3, pausa = 0.
- **Recupero graduale**: `overdue_recovery_cap = min(arretrate, max(ceil(arretrate·0.5), 3), capacità_ripetizione)`.
- Ogni decisione è un `EngineDecision { kind, title, detail, impact }` in italiano, mostrato all'utente (Home, Piano, Saturazione, note di sessione).

### Session Engine — `engines/session.rs`
- `build_queue(candidati, configurazione)`:
  1. ripetizioni scadute ordinate per urgenza (scadenza più vecchia, poi stabilità più bassa, poi più errori), limitate da `max_reviews` e dal cap arretrati;
  2. nuove carte con budget residuo per mazzo, round-robin tra mazzi, quota di direzione per il vocabolario (`selezioni/quota` minimo), nessuna carta nuova duplicata nelle due direzioni nella stessa sessione;
  3. combinazioni kana solo se `combo_eligible` (entrambi i componenti disponibili);
  4. studio anticipato: carte future marcate `was_early`, max 10, in coda;
  5. interleaving (una nuova ogni 3 ripetizioni), troncamento a `max_items`.
- `requeue_item` per carte in apprendimento/recupero (max 3 ri-presentazioni).
- Le scadenze originali non vengono toccate in studio anticipato/modalità libera: l'applicazione della revisione salta l'aggiornamento di `card_progress`.

### Kana Engine — `engines/kana.rs`
- 46 base per script, kana piccoli (ゃゅょっ / ャュョッ), diacritici (゛ ゜), vocali piccole katakana (ァィゥェォ).
- Combinazioni didattiche generate: dakuten (20/script + ヴ), handakuten (5/script), yōon (33/script), suoni estesi katakana (30). Totale 146, contro 2116 coppie teoriche.
- `diagnose(combo, risposta)`: confronto con canonicalizzazione romaji (varianti sya/sha, ti/chi, tu/tsu, hu/fu, zi/ji, ou/oo, ecc.) e classificazione: `correct`, `small_kana`, `base_kana`, `combination`, `pronunciation`, `recognition`, `wrong_kana`, con componente responsabile e carte da rivedere.
- Eleggibilità: `base_available && small_available`, dove un componente è disponibile se la sua carta è stata appresa/conosciuta/posizionata oppure è `unlocked_by_default`.

### Writing Engine — `engines/writing.rs`
- Convertitore romaji → kana (hiragana/katakana): digrammi, yōon, sokuon (doppie consonanti, `tch`), `n`/`nn`/`n'`, vocali lunghe (`-` → ー), suoni estesi, varianti ortografiche.
- `check_writing(forme_accettate, input, script)`:
  - accetta kana digitati, romaji convertito, kanji (se tra le forme accettate) e varianti valide di vocale lunga (ー / vocale ripetuta / おう・おお / えい・ええ);
  - diff LCS tra kana attesi e ottenuti; classifica `sokuon`, `small_kana`, `dakuten`, `long_vowel`, `script_mismatch`, `wrong_kana`, `missing_kana`, `extra_kana`, `wrong_kanji`, `invalid_romaji`, `empty`;
  - output: risposta normalizzata, kana convertito, atteso, tipi di errore con etichette italiane, diff (mancanti/in più/errati), spiegazione in italiano, `semantic_preserved = true`.
- Nel flusso di risposta (`apply_review`), se la scrittura è errata la valutazione viene limitata a `Hard` (2); l'esito viene sempre salvato in `writing_attempts`.

### Known Word — `engines/known_word.rs`
- Solo vocaboli, solo prima esposizione, per direzione: Good/Easy → `known_before` (origin `existing`, budget rimborsato, non conta come appreso, verifica programmata); Hard → `consolidate`; Again → apprendimento normale.

## 3. Sessione di studio: flusso

1. `POST /api/sessions` (o costruzione locale offline): calcola piano e capacità, carica progressi e combinazioni, costruisce i candidati, calcola il budget residuo (budget − usate oggi), chiama `build_queue`, salva `study_sessions` con `plan` e `state { queue, answered, results, new_used, notes }`.
2. Ogni risposta `POST /api/sessions/{id}/answer` → `service::apply_review` in **transazione**: aggiorna `card_progress` (upsert per `(user, card, direction)`), inserisce `review_history` (id = `op_id` del client → idempotenza), inserisce `change_log`; poi aggiorna lo stato della sessione (pop dalla coda, eventuale requeue, rimborso budget Known Word, risultati). Se la sessione è chiusa dall'app, lo stato è sul server e `GET /api/sessions/active` (o `POST /api/sessions` con `resume: true`) la riprende.
3. Se l'operazione `op_id` è già presente, `answer` restituisce l'esito registrato senza far avanzare di nuovo la coda; `sync/push` fa lo stesso a livello di operazione.

## 4. Offline e sincronizzazione

**Online:** il frontend usa sempre l'API. Dopo ogni bootstrap/risposta aggiorna la cache IndexedDB.

**Offline (o rete caduta a metà sessione):**
1. `GET /api/bootstrap` fallisce → il frontend carica `fudatomo:bootstrap-cache` da IndexedDB e segna `online = false`.
2. `startSession` costruisce la coda localmente con `features/study/engine.ts` (`buildLocalQueue`): stesse regole di budget, direzioni, combinazioni eleggibili, urgenza.
3. `answer` applica `applyLocalReview` (specchio TS di FSRS + Known Word + scrittura base), aggiorna la copia locale dei progressi, la sessione locale (persistita in IndexedDB: chiusura dell'app senza perdite) e aggiunge un'operazione all'outbox:
   ```json
   {
     "id": "uuid",
     "entity_type": "review", "entity_id": "hiragana-あ", "op_type": "review.create",
     "payload": { "card_id": "...", "direction": "jp_it", "rating": 3, "elapsed_ms": 1500,
                  "reviewed_at": 1700000000000, "was_early": false, "free_mode": false,
                  "writing_input": null, "base_version": 2 },
     "client_timestamp": 1700000000000, "base_version": 2, "device_id": "uuid"
   }
   ```
4. Al ritorno della connessione (`online` event, `Sincronizza ora`, avvio app con outbox non vuota): `POST /api/sync/push` in batch. Il backend elabora ogni operazione in modo idempotente:
   - se l'id esiste in `sync_operations` → restituisce l'esito memorizzato (`duplicate: true`);
   - per le revisioni chiama `apply_review` con `op_id = operation.id` (seconda barriera di idempotenza su `review_history.id`);
   - se `base_version` non corrisponde alla versione corrente del progresso → registra un conflitto (`sync_conflicts`, risoluzione `rebase_review`) e applica comunque la revisione sullo stato più recente, preservando lo storico;
   - le operazioni fallite restano nell'outbox; quelle riuscite/duplicate vengono rimosse.
5. Il frontend poi ricarica `GET /api/bootstrap` (autorità del server) e aggiorna la cache.
6. `GET /api/sync/pull?since=<ts>` espone il `change_log` incrementale per client che vogliono sincronizzazioni parziali.

**Conflitti per entità:**
- `review` (append-only): mai persa, mai duplicata; conflitto = rebase sulla versione più recente.
- `user_settings`: last-write-wins per timestamp (`client_timestamp` vs `updated_at`), con conflitto `server_wins` registrato se il client è più vecchio o se `base_version` non coincide (`PUT /api/settings`).
- `study_sessions`: versionamento ottimistico (`version`); una versione più vecchia non sovrascrive (conflitto `server_wins`).
- `scheduled_breaks`: create/delete idempotenti per id.

**Dispositivi:** `devices` registra id, nome, ultimo accesso; ogni operazione porta `device_id`.

## 5. Autenticazione e sicurezza
- Password: Argon2id (salt casuale); minimo 8 caratteri; email normalizzata; errori di login generici.
- Sessioni: token casuale 256 bit, salvato solo come SHA-256 in `auth_sessions` con scadenza (default 30 giorni). Logout cancella la riga.
- Tutti gli endpoint applicativi richiedono `Authorization: Bearer <token>` (estrattore `AuthUser`); ogni query filtra per `user_id`, quindi un utente non può leggere/modificare dati altrui; sessioni e carte verificate per appartenenza.
- Validazione lato server: rating 1–4, direzioni ammesse, lunghezze, date `YYYY-MM-DD`, tipi di giornata, limiti sui batch (max 500 operazioni), `elapsed_ms` clampato, limiti sui payload (max 10 carte extra, giorni piano 1–30).
- Gli errori del database non vengono esposti al client (messaggio generico + log).
- CORS configurabile (`CORS_ORIGIN`); in produzione il frontend è servito dalla stessa origine del backend.
- I contenuti didattici sono condivisi e separati dai dati personali (nessuna tabella personale contiene contenuti; le tabelle contenuto non hanno `user_id`).

## 6. Frontend: stato e routing
- `app/store.ts` (zustand) incapsula: bootstrap, sessione (server o locale), outbox, sincronizzazione, impostazioni ottimistiche con rollback via refresh, toast, account.
- Routing: `/onboarding`, `/studio` (schermata a tutto schermo senza navigazione), `/`, `/mazzi`, `/mazzi/:slug`, `/progressi`, `/statistiche`, `/piano`, `/piano-adattivo`, `/impostazioni`.
- Layout: bottom navigation a 5 sezioni su mobile (con aree sicure `env(safe-area-inset-*)`), sidebar su desktop ≥ 980px.
- PWA: `vite-plugin-pwa` genera manifest e service worker Workbox (precache dell'app shell e dei font, `navigateFallback` SPA, nessuna cache sulle chiamate `/api` per lasciare la gestione offline allo store e alla cache IndexedDB versionata).
- Accessibilità: ruoli e `aria-*` su switch, radiogroup, progressbar, dialog; focus visibile; etichette non solo cromatiche (icone + testo); testo ridimensionabile (toggle testo grande), riduzione animazioni (preferenza di sistema + impostazione), scorciatoie tastiera 1–4 e Invio nelle sessioni.

## 7. Scelte e limiti dichiarati
- Le soglie della Learning Capacity (40/75/90) e i pesi sono euristiche iniziali dichiarate come parametri configurabili, non valori scientifici universali.
- Il pitch accent non è incluso nei contenuti per non introdurre dati non verificati.
- La versione offline del motore (`features/study/engine.ts`) è uno specchio semplificato usato solo per continuità offline: al ritorno online le revisioni vengono ricalcolate dal backend Rust, che resta autorevole.
- Il riconoscimento della scrittura manuale (tratto) non è implementato: la Writing Practice supporta tastiera giapponese e input romaji come richiesto («se tecnicamente implementabile»).

## 8. Struttura del codice e contratto dei tipi

### Backend — strati obbligatori
```
routes → middleware → handlers → services → repositories → database
```
- **`src/routes/mod.rs`** — tabella delle route axum e `AppState`; nessuna logica.
- **`src/middleware/`** — `AuthUser` (estrattore bearer → utente), `ensure_owner`, CORS e tracing.
- **`src/handlers/`** — un file per area; deserializza i DTO, chiama `validate()`, invoca un servizio e mappa il risultato in un DTO di risposta. Nessuna regola di business, nessun SQL.
- **`src/dto/`** — DTO di richiesta/risposta con `#[derive(schemars::JsonSchema)]`; i DTO di richiesta implementano `Validate` (rating 1–4, direzioni ammesse, date `YYYY-MM-DD`, limiti di lunghezza e di batch, enum). I nomi dei campi JSON sono il contratto con il frontend.
- **`src/services/`** — regole di business e orchestrazione delle transazioni (es. `services::review` applica una revisione in un'unica transazione: progresso + storico + change_log). I servizi chiamano motori e repository, mai SQL diretto.
- **`src/repositories/`** — **tutto l'SQL** (verificato: `sqlx::query`/`raw_sql` compaiono solo qui e nel runner migrazioni `db.rs`), compatibile SQLite/PostgreSQL via `sqlx::Any`. Un'unica query con `?` viene adattata da `db::sql()` (`?` → `$1, $2…` su PostgreSQL, ignorando i `?` dentro stringhe SQL); le migrazioni sono eseguite istruzione per istruzione nella stessa transazione.
- **`src/engines/`** — motori puri (FSRS, Load, Session, kana, writing, known word), indipendenti da HTTP e database.
- **`src/models.rs`** — strutture di dominio e `Role` (`Guest` per account ospite, `Student` per account con email/password). Le regole di visibilità sono applicate lato server: ogni query è filtrata per `user_id` e un utente non può leggere né modificare dati di altri (test `users_cannot_access_or_mutate_another_users_data`). Il ruolo non cambia i dati restituiti: non esistono dati "nascosti" oltre a quelli di altri utenti.
- **`src/error.rs`** — un unico tipo d'errore centrale con mapping HTTP e corpo JSON uniforme.
- **`src/config.rs`**, **`migrations/`**, **`src/db.rs`** — configurazione, migrazioni versionate, pool e migration runner.

### Frontend — struttura obbligatoria
```
src/{app, pages, features, components/ui, hooks, api, types, styles}
```
- **`app/`** — `App.tsx` (router, effetti online/offline), `Layout.tsx` (shell, navigazione, stato sync), `store.ts` (stato zustand e flussi offline/online).
- **`pages/`** — pagine di route; sottili, compongono feature/componenti.
- **`features/`** — una cartella per feature: `study/` (specchio TS del motore per l'offline, `RatingStamps`, `useSessionTimer`), `settings/` (sezioni delle sottopagine), `progress/`.
- **`components/ui/`** — componenti riutilizzabili (icone, illustrazione, capacity ring, `NumberStepper`, modale).
- **`hooks/`** — `useStats`, `usePlan`, `useOnlineStatus`.
- **`api/`** — **unico modulo che parla con il backend** (`client.ts` con `fetch`, token, device id; `endpoints.ts` con tutte le chiamate REST; `offline.ts` con cache IndexedDB/outbox/sessione locale). Nessun altro file usa `fetch` verso `/api`.
- **`types/`** — `index.ts` (barrel) + `generated.ts` + `dto.schema.json`.
- **`styles/`** — `global.css` (design system «Yūyake», vedi `docs/UI_UX.md`).
- **`utils/`** — funzioni pure di formattazione/etichette.

### Contratto API: DTO Rust → tipi TypeScript
1. I DTO Rust in `backend/src/dto/` derivano `JsonSchema`.
2. `cargo run --bin export_dto` esporta `frontend/src/types/dto.schema.json` (draft-07, definizioni per nome DTO).
3. `frontend/scripts/generate-types.mjs` genera `frontend/src/types/generated.ts` (interfacce, union di enum, campi opzionali da `required`, `$ref` risolti).
4. `frontend/src/types/index.ts` riesporta `generated.ts` e mantiene solo alias/frontend-only types senza mai sovrascrivere un nome del contratto.
5. `npm run check:dto` rigenera in memoria e verifica: schema presente, `generated.ts` identico a quanto produrrebbe il generatore (quindi ogni modifica ai DTO Rust senza rigenerazione fa fallire il controllo), nessun tipo scritto a mano che oscuri una definizione dello schema. `npm run dto` esegue l'intera catena.
