# Fudatomo

**Fudatomo** è un'applicazione completa per imparare il giapponese con ripetizione dilazionata (SRS, motore FSRS), apprendimento adattivo e monitoraggio intelligente dei progressi. Funziona come sito web, come PWA installabile su smartphone/tablet/desktop e offline.

- **Frontend:** React 18 + TypeScript + Vite, PWA con service worker, cache locale IndexedDB e coda di sincronizzazione offline.
- **Backend:** Rust (axum + sqlx `Any`), motori SRS/adattivo/sessione indipendenti dall'interfaccia, API REST documentate.
- **Database:** SQL — SQLite per l'installazione locale/offline, PostgreSQL per il server. Stessa logica applicativa, migrazioni versionate per entrambe le dialetti.
- **Contenuti:** 46 hiragana + 46 katakana + kana piccoli + 146 combinazioni kana dinamiche, 500 vocaboli, 120 strutture grammaticali.

L'interfaccia è in italiano; la lingua da apprendere è il giapponese.

---

## Avvio rapido

### Prerequisiti

- Node.js ≥ 20 e npm
- Rust ≥ 1.80 (toolchain stabile, `cargo`)
- (Solo per il server) PostgreSQL 16 oppure Docker

### 1. Build del frontend

```bash
cd frontend
npm install
npm run build        # genera frontend/dist (PWA inclusa)
```

### 2. Avvio del backend locale (SQLite, offline-first)

```bash
cd backend
DATABASE_URL="sqlite://data/fudatomo.db?mode=rwc" \
STATIC_DIR=../frontend/dist \
PORT=8080 \
cargo run --release -- serve
```

Apri **http://localhost:8080**. Al primo avvio il backend:

1. applica le migrazioni SQLite versionate (`migrations/sqlite/`);
2. crea i contenuti didattici condivisi (mazzi, carte, kana, combinazioni, vocabolario, grammatica);
3. serve il frontend compilato come PWA installabile.

Il database locale è il file `backend/data/fudatomo.db`. Nessun dato fittizio: i contenuti provengono dai dataset reali in `backend/assets/content/`.

### 3. Sviluppo con hot reload

Terminale 1 (backend):

```bash
cd backend
DATABASE_URL="sqlite://data/fudatomo.db?mode=rwc" HOST=127.0.0.1 PORT=8080 cargo run -- serve
```

Terminale 2 (frontend con proxy `/api` → `127.0.0.1:8080`):

```bash
cd frontend
npm run dev          # http://localhost:5173
```

### 4. Avvio con Docker (il modo più semplice)

Serve solo Docker con Compose. Nessuna configurazione:

```bash
docker compose up -d --build      # oppure: ./fudatomo-docker.sh up
# → http://localhost:8080
```

Il database SQLite vive nel volume Docker `fudatomo_data` (i dati sopravvivono a riavvii e aggiornamenti). Per fermare: `docker compose down`. Per aggiornare dopo modifiche: `./fudatomo-docker.sh update`.

Per la modalità server con PostgreSQL:

```bash
POSTGRES_PASSWORD='cambia-questa-password' docker compose -f docker-compose.postgres.yml up -d --build
```

Vedi [`docs/DEPLOY.md`](docs/DEPLOY.md) per deploy su server, HTTPS, PWA e backup.

---

## Test

```bash
cd backend && cargo test                 # unitari (motori, DTO, contenuti) e integrazione API
cd frontend && npm test                  # unitari (motore, store, client API, componenti)
cd frontend && npm run test:coverage     # come sopra, con copertura
cd frontend && npm run check:dto         # contratto tipi TypeScript ↔ DTO Rust
cd frontend && npm run test:e2e          # Playwright: app compilata + backend vero, database usa e getta
cd frontend && npm run test:all          # tutto quanto sopra
```

Per gli e2e serve Chromium di Playwright (`npx playwright install chromium`).

Copertura dei test richiesti: motore SRS, motore adattivo, combinazioni kana, riconoscimento errori kana, Known Word Detection, due direzioni del vocabolario, Writing Practice, sincronizzazione offline/online idempotente, risoluzione conflitti, persistenza/ripresa delle sessioni, migrazioni SQL, API REST. Gli e2e coprono ogni pagina su viewport mobile (390×844), navigazione e studio anche su desktop (1280×800), e il flusso offline→online con service worker attivo.

---

## Struttura del progetto

Il flusso dati è rigorosamente **Frontend ↔ Backend ↔ Database**: il frontend non accede mai al database (nessun SQL, driver o credenziale nel client); l'unico canale è l'API REST JSON del backend.

```
Fudatomo/
├── backend/                          # Rust (axum + sqlx Any)
│   ├── src/
│   │   ├── main.rs                   # avvio server, migrazioni, seeding
│   │   ├── routes/                   # tabella delle route + AppState (router axum)
│   │   ├── middleware/               # AuthUser (bearer), CORS, tracing
│   │   ├── handlers/                 # handler HTTP sottili: validano i DTO e chiamano i servizi
│   │   ├── dto/                      # DTO richiesta/risposta validati + JSON Schema
│   │   ├── services/                 # regole di business e transazioni
│   │   ├── repositories/             # TUTTO l'SQL (SQLite/PostgreSQL via sqlx Any)
│   │   ├── engines/                  # motori puri: memory (FSRS), load, session, kana, writing, known_word
│   │   ├── models.rs                 # modelli di dominio + Role (Guest/Student; visibilità = soli dati propri)
│   │   ├── error.rs                  # tipo d'errore centrale → { "error": { code, message } }
│   │   ├── config.rs, db.rs          # configurazione, pool Any, runner migrazioni
│   │   └── bin/export_dto.rs         # esporta lo JSON Schema dei DTO Rust
│   ├── migrations/
│   │   ├── sqlite/                   # 001_init.sql, 002_new_cards_defaults.sql
│   │   └── postgres/                 # stesse migrazioni con tipi PostgreSQL
│   ├── assets/content/               # vocab.tsv (500), grammar.tsv (120)
│   └── tests/api.rs                  # test di integrazione (API, sessioni, sync, ownership, migrazioni)
├── frontend/                         # React + TypeScript + Vite + PWA
│   ├── scripts/check-dto-contract.mjs # verifica che i tipi TS siano generati/sincronizzati con i DTO Rust
│   ├── src/
│   │   ├── app/                      # App.tsx (routing, effetti online/offline), Layout.tsx (shell), store.ts (zustand)
│   │   ├── pages/                    # Onboarding, Home, Mazzi, Dettaglio mazzo, Studio, Progressi, Statistiche, Piano, Saturazione, Impostazioni
│   │   ├── features/                 # una cartella per feature: study (motore offline, RatingStamps, timer), settings (sottopagine)
│   │   ├── components/ui/            # componenti riutilizzabili: Icons, Landscape, ProgressRing, NumberStepper, Modal
│   │   ├── hooks/                    # useStats, usePlan, useOnlineStatus
│   │   ├── api/                      # UNICO punto che parla col backend: client.ts, endpoints.ts, offline.ts (IndexedDB)
│   │   ├── types/                    # index.ts (barrel) + generated.ts (dai DTO Rust) + dto.schema.json
│   │   ├── utils/format.ts           # etichette e formattazione
│   │   └── styles/global.css         # design system «Mitate» (editoriale + ukiyo-e)
│   └── vite.config.ts                # PWA manifest + service worker (Workbox)
├── docs/
│   ├── ARCHITECTURE.md               # confini, strati, motori, offline, sincronizzazione, sicurezza
│   ├── API.md                        # documentazione degli endpoint REST
│   ├── DATABASE.md                   # schema, entità, migrazioni, versionamento
│   ├── ART_DIRECTION.md              # direzione artistica «Mitate»: palette, tipografia, illustrazioni, composizioni
│   ├── UI_UX.md                      # ergonomia, accessibilità, design system, fonti
│   └── DEPLOY.md                     # installazione locale, deploy web, Docker, backup
├── design-preview/                   # screenshot del design attuale (Home, Studio, Impostazioni…)
├── design-assets/ui/                 # mockup iniziali di riferimento (non usati come asset di produzione)
├── Dockerfile                        # build multi-stage frontend + backend
├── docker-compose.yml                # avvio facile: Fudatomo + SQLite (volume persistente)
├── docker-compose.postgres.yml       # deploy server: Fudatomo + PostgreSQL
└── fudatomo-docker.sh                # script: up / down / logs / update / status
```

### Contratto dei tipi (DTO Rust → TypeScript)
I DTO di richiesta/risposta vivono in `backend/src/dto/` (validazione con `Validate`) e derivano `schemars::JsonSchema`. Il binario `cargo run --bin export_dto` genera `frontend/src/types/dto.schema.json`; `frontend/scripts/generate-types.mjs` produce `frontend/src/types/generated.ts`; `npm run check:dto` fallisce se lo schema Rust e i tipi TypeScript non sono sincronizzati. Aggiornamento completo: `npm run dto` (riesporta lo schema, rigenera i tipi, esegue il controllo).

---

## Funzionalità principali

### Contenuti e sblocco
- **Hiragana** (46 base + kana piccoli, disponibile subito), **Katakana** (sbloccabile completando i 46 hiragana base), **Vocabolario** (500 vocaboli, sbloccabile con gli hiragana), **Grammatica** (120 strutture, sbloccabile dopo 10 vocaboli). Opzione esplicita «Salta prerequisiti».
- **Nuove carte al giorno (default):** 5 Hiragana, 5 Katakana, 5 Vocabolario, 1 Grammatica — modificabili per mazzo dalle Impostazioni; il motore adattivo può ridurle o aumentarle gradualmente.
- **Combinazioni kana dinamiche**: non vengono create tutte le coppie teoriche; una combinazione come みゃ compare solo quando み e ゃ sono disponibili. Gli errori sulle combinazioni individuano il componente responsabile (kana base, kana piccolo, combinazione, pronuncia, riconoscimento).
- **Onboarding** con livello di conoscenza pregressa e test di posizionamento facoltativo; i contenuti già conosciuti (origin `existing`/`placement`) non contano come appresi con Fudatomo.

### Apprendimento
- **FSRS** con valutazioni Di nuovo / Difficile / Bene / Facile; stati nuova, apprendimento, consolidamento, matura (≥ 21 giorni), da recuperare; storico completo delle revisioni, stabilità, difficoltà, tempo di risposta.
- **Vocabolario bidirezionale** (jp→it / it→jp / entrambe con quota personalizzabile) con progressi indipendenti.
- **Writing Practice** opzionale, attivabile globalmente, per mazzo o durante la sessione (si applica alle carte successive): tastiera giapponese o romaji, verifica di kana, kana piccoli, sokuon, dakuten/handakuten, vocali lunghe, varianti valide e kanji; dopo un errore mostra risposta data, corretta, elementi mancanti/errati e spiegazione. Un errore di scrittura limita la valutazione a «Difficile» senza azzerare la conoscenza del significato.
- **Known Word Detection** per direzione: Bene/Facile alla prima esposizione = parola già conosciuta (non consuma il budget, non conta come appresa, verifica programmata); Difficile = da consolidare; Di nuovo = apprendimento normale.
- **Adaptive Learning Engine**: Learning Capacity 0–100 (fasce 40/75/90 configurabili), budget nuove carte per mazzo, recupero graduale degli arretrati, aumenti solo dopo 3 giorni consecutivi in zona alta e max +1 carta/giorno per mazzo, decisioni spiegate all'utente.
- **Sessioni**: singolo mazzo/multi-mazzo, ripresa dopo pausa o chiusura, budget condiviso, studio anticipato (non modifica le scadenze), nuove carte extra contrassegnate, modalità libera, giornata leggera, pausa programmata, recupero graduale, modalità intensiva, tempo limitato (5–60 min).

### Offline e sincronizzazione
- PWA installabile (service worker Workbox, manifest, icone, font self-hosted).
- Cache IndexedDB di mazzi, carte, progressi, impostazioni, piano e sessioni; sessione locale realmente funzionante offline.
- Coda di operazioni (outbox) con UUID e timestamp; invio idempotente a `POST /api/sync/push`: una revisione mai duplicata. Conflitti registrati in `sync_conflicts` e risolti automaticamente (es. `rebase_review` preservando lo storico).

### Altre pagine
Home, Mazzi (con configurazione per mazzo), Progressi, Statistiche, «Come funziona la saturazione», Piano di studio (7 giorni + pause/giornate speciali), Impostazioni (account, lingua, direzioni, scrittura, nuove carte, tempo, notifiche, sync/offline, preferenze grafiche, backup/ripristino).

---

## Documentazione tecnica

- [Architettura](docs/ARCHITECTURE.md) — confini tra frontend, backend, database locale e server remoto; motori; flussi; sicurezza.
- [API REST](docs/API.md) — tutti gli endpoint con richieste, risposte ed errori.
- [Database](docs/DATABASE.md) — schema SQL, relazioni, migrazioni, versionamento e sincronizzazione.
- [Deploy e installazione](docs/DEPLOY.md) — locale, web con PostgreSQL/Docker, HTTPS, backup, aggiornamento.
- [UI/UX, ergonomia e design system](docs/UI_UX.md) — regole (WCAG, Apple HIG, Material, NN/g), scelte anti-AI-slop, palette con contrasti, stepper, sottopagine Impostazioni.
- [Direzione artistica «Mitate»](docs/ART_DIRECTION.md) — principio, palette, tipografia, sistema illustrativo, composizioni per schermata.

## Design

Stile **«Mitate» (見立て)** — editoriale giapponese contemporaneo + illustrazione ukiyo-e: notte d'inchiostro prugna `#170F1C`, sole terracotta `#E8643F`→`#F39268`, crema washi `#F6E2C4`, onda indaco, bambù oliva, lanterne; display serif **Fraunces**, interfaccia **Karla**, giapponese **Shippori Mincho** (self-hosted). Illustrazioni originali SVG offline: alba sul Fuji con ramo di sakura che esce dalla cornice, carta di studio con Grande Onda di Hokusai, torii al tramonto, copertine dei mazzi (Onda, Bambù, Lanterne, Pagoda). Valutazioni SRS in griglia 2×2 colorata con icone (Ancora / Difficile / Bene / Facile); navigazione mobile a 4 tab con hub «Altro». Dettagli in [`docs/ART_DIRECTION.md`](docs/ART_DIRECTION.md), [`docs/UI_UX.md`](docs/UI_UX.md) e screenshot in `design-preview/`.
