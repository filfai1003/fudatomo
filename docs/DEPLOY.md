# Installazione, avvio e deploy

## 1. Requisiti

| Componente | Versione |
|---|---|
| Node.js / npm | ≥ 20 (testato con Node 24) |
| Rust / Cargo | ≥ 1.80 stabile |
| SQLite | incluso (nessuna installazione: driver bundled in sqlx) |
| PostgreSQL | 16 (solo per il server) |
| Docker + Compose | opzionale, per il deploy web |

## 2. Installazione locale (SQLite, funziona offline)

```bash
# 1. Frontend (build PWA)
cd frontend
npm install
npm run build                 # produce frontend/dist con service worker e manifest

# 2. Backend (compila ed avvia)
cd ../backend
DATABASE_URL="sqlite://data/fudatomo.db?mode=rwc" \
STATIC_DIR=../frontend/dist \
HOST=0.0.0.0 PORT=8080 \
cargo run --release -- serve
```

Aprire `http://localhost:8080` (o `http://<ip-del-pc>:8080` da smartphone nella stessa rete).
Al primo avvio: migrazioni SQLite → seed dei contenuti (4 mazzi, 866 carte, 160 componenti kana, 146 combinazioni) → server.

**Installazione come app (PWA):**
- **Chrome/Edge desktop:** icona di installazione nella barra indirizzi (o menu → «Installa Fudatomo»).
- **Android (Chrome):** menu → «Aggiungi a schermata Home / Installa app».
- **iPhone/iPad (Safari):** Condividi → «Aggiungi a schermata Home».
- Su smartphone è richiesto **HTTPS** (o `localhost`) perché il service worker e l'installazione PWA siano attivi. Per usare la PWA da un telefono sulla rete locale in HTTP, esporre il backend dietro HTTPS (vedi §4) oppure usare un tunnel TLS.

**Dove sono i dati:** il file `backend/data/fudatomo.db` contiene contenuti e dati personali. La cartella `data/` è creata automaticamente (aggiunta a `.gitignore`).

### Avvio senza frontend compilato (solo API)
Se `STATIC_DIR` non è impostato il backend risponde solo su `/api/*` (utile con un frontend servito separatamente).

### Modalità sviluppo (hot reload)
```bash
# terminale 1
cd backend && DATABASE_URL="sqlite://data/fudatomo.db?mode=rwc" HOST=127.0.0.1 PORT=8080 cargo run
# terminale 2
cd frontend && npm run dev        # http://localhost:5173 (proxy /api → 127.0.0.1:8080)
```

### Configurazione del backend
Variabili d'ambiente (o argomenti CLI `--db`, `--database-url`, `--host`, `--port`, `--static-dir`):

| Variabile | Default | Descrizione |
|---|---|---|
| `FUDATOMO_DB` | `sqlite` | `sqlite` oppure `postgres` |
| `DATABASE_URL` | `sqlite://data/fudatomo.db?mode=rwc` | Connessione SQLite o PostgreSQL |
| `HOST` | `0.0.0.0` | Interfaccia di ascolto |
| `PORT` | `8080` | Porta HTTP |
| `STATIC_DIR` | — | Cartella del frontend compilato da servire |
| `SESSION_TTL_DAYS` | `30` | Durata delle sessioni di autenticazione |
| `CORS_ORIGIN` | — (qualsiasi) | Origine consentita per CORS in sviluppo |

Esempio in `backend/.env.example`. Il backend non legge automaticamente file `.env`: esportare le variabili o passare gli argomenti CLI.

## 3. Avvio e deploy con Docker

### 3.1 Avvio facile (SQLite, zero configurazione)
```bash
# dalla radice del progetto
docker compose up -d --build          # oppure: ./fudatomo-docker.sh up
# → http://localhost:8080
```
- Un solo servizio `fudatomo` (immagine multi-stage: build frontend → build Rust release → runtime Debian slim con frontend statico).
- Database SQLite nel volume Docker `fudatomo_data` (persistente tra riavvii e aggiornamenti).
- Porta personalizzata: `FUDATOMO_PORT=8090 docker compose up -d` oppure `PORT=8090 ./fudatomo-docker.sh up`.
- Lo script `./fudatomo-docker.sh` supporta: `up`, `up --postgres`, `down`, `logs`, `update`, `status`; attende che `/api/health` risponda e stampa l'URL.

### 3.2 Modalità server con PostgreSQL
```bash
POSTGRES_PASSWORD='password-lunga-e-casuale' FUDATOMO_PORT=8080 \
  docker compose -f docker-compose.postgres.yml up -d --build
# oppure
./fudatomo-docker.sh up --postgres
```
- Servizi: `db` (postgres:16-alpine, volume `fudatomo_pgdata`) e `fudatomo`.
- Il backend applica le migrazioni `migrations/postgres/` e il seed al primo avvio.
- Healthcheck: `GET /api/health` (usato anche dal `HEALTHCHECK` dell'immagine).
- Aggiornamento: `git pull && ./fudatomo-docker.sh update` (il volume del database resta).
- Log: `docker compose logs -f fudatomo` o `./fudatomo-docker.sh logs`.

### 3.3 File coinvolti
- `Dockerfile` — build multi-stage (node:22-alpine → rust:1-bookworm → debian:bookworm-slim).
- `.dockerignore` — esclude `node_modules`, `target`, `dist`, dati locali e mockup dal contesto di build.
- `docker-compose.yml` — avvio facile con SQLite.
- `docker-compose.postgres.yml` — server con PostgreSQL.

### HTTPS e reverse proxy (consigliato in produzione)
La PWA richiede HTTPS. Esempio con Caddy (certificati automatici):

```
# Caddyfile
fudatomo.example.com {
    reverse_proxy fudatomo:8080
}
```

Con Nginx:

```nginx
server {
    listen 443 ssl http2;
    server_name fudatomo.example.com;
    # ssl_certificate ...;
    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

Esporre solo il reverse proxy; PostgreSQL e il backend restano sulla rete interna di Compose.

### Deploy manuale senza Docker
1. `cd frontend && npm ci && npm run build`.
2. `cd ../backend && cargo build --release` → binario `target/release/fudatomo`.
3. Avviare con `FUDATOMO_DB=postgres DATABASE_URL=postgres://utente:password@host:5432/fudatomo STATIC_DIR=/percorso/dist PORT=8080 ./fudatomo serve` (es. come servizio systemd).
4. Mettere il reverse proxy HTTPS davanti.

Migrazioni: vengono eseguite automaticamente all'avvio (in transazione, una sola volta). Non è necessario un comando separato.

## 4. Backup e ripristino

**Dal'app (per utente):** Impostazioni → «Esporta backup» scarica un JSON con progressi, storico, sessioni, impostazioni, metriche, pause, tentativi di scrittura. «Ripristina da file» reinserisce i dati senza duplicare revisioni (`POST /api/restore`). Impostazioni → «Elimina tutti i dati» azzera definitivamente i dati personali (conferma digitata «ELIMINA»; gli account ospite vengono eliminati, gli account registrati restano con accesso attivo e impostazioni ai default).

**SQLite (intero database):**
```bash
sqlite3 backend/data/fudatomo.db ".backup 'backup-$(date +%F).db'"
# ripristino: fermare il backend e sostituire il file
```

**PostgreSQL:**
```bash
docker compose exec db pg_dump -U fudatomo fudatomo > backup-$(date +%F).sql
docker compose exec -T db psql -U fudatomo fudatomo < backup-2026-01-01.sql
```

## 5. Verifica dopo il deploy

```bash
curl -s http://localhost:8080/api/health          # {"status":"ok",...,"database":true}
curl -sI http://localhost:8080/ | head -1          # 200 (index.html)
curl -s http://localhost:8080/manifest.webmanifest # manifest PWA
```

Nel browser (DevTools → Application): «Service worker» attivo, «Manifest» valido, cache precache popolata; dopo una visita online i contenuti restano disponibili disattivando la rete.

## 6. Test automatici

```bash
cd backend && cargo test          # 71 test unitari (motori, DTO, contenuti, placeholder SQL) + 18 test di integrazione API
cd frontend && npm test           # 18 test (motore offline, scrittura, coda, Known Word)
cd frontend && npm run check:dto  # contratto tipi TypeScript ↔ DTO Rust (102 definizioni)
cd frontend && npm run typecheck  # controllo TypeScript
```

I test del backend usano un database SQLite in memoria con le migrazioni reali (`sqlite::memory:`), quindi non richiedono servizi esterni.

## 7. Risoluzione dei problemi

| Sintomo | Causa / rimedio |
|---|---|
| `connessione al database fallita` all'avvio | Per SQLite verificare la cartella di `DATABASE_URL`; per Postgres che il container `db` sia healthy e la password coincida con `POSTGRES_PASSWORD`. |
| La PWA non si installa da smartphone | Serve HTTPS (o localhost) e il service worker attivo; verificare che `frontend/dist` sia stato servito con `STATIC_DIR`. |
| Dopo il deploy non vedo il nuovo frontend | Eseguire `npm run build` e riavviare il backend (o ricostruire l'immagine Docker); il service worker aggiorna al successivo caricamento (`autoUpdate`). |
| Login fallisce con 401 | Password minimo 8 caratteri; la sessione scade dopo `SESSION_TTL_DAYS` giorni. |
| Offline: l'app mostra «Nessuna copia locale» | È necessario aver caricato l'app almeno una volta online con un account (ospite o registrato) per popolare la cache IndexedDB. |
| Sincronizzazione bloccata | Controllare il banner in alto («operazioni in attesa»): toccare per riprovare; verificare `GET /api/health`. Le operazioni restano nell'outbox finché non vanno a buon fine. |

## 8. Pubblicazione su GitHub e Railway

### GitHub
```bash
git remote add origin https://github.com/<utente>/fudatomo.git
git push -u origin main
```
Il repository contiene il codice sorgente, i test, la documentazione e `railway.json` (build Dockerfile + healthcheck `/api/health`). Sono esclusi da `.gitignore`: `.claude/`, `.env`, build locali (`target/`, `node_modules/`, `dist/`), database locali, mockup di riferimento e file segnaposto obsoleti.

### Railway (frontend + backend + PostgreSQL)
Il progetto usa **un'immagine Docker unica** (frontend compilato servito dal backend Rust) e un database PostgreSQL gestito da Railway.

Servizi previsti nel progetto Railway:

| Servizio | Ruolo | Variabili |
|---|---|---|
| `Postgres` | database gestito | — |
| `fudatomo` | app completa: frontend PWA su `/`, API su `/api` | `DATABASE_URL=${{Postgres.DATABASE_URL}}`, `FUDATOMO_DB=postgres`, `STATIC_DIR=/app/static` |
| `backend-fudatomo` | solo API (nessun frontend) | `DATABASE_URL=${{Postgres.DATABASE_URL}}`, `FUDATOMO_DB=postgres`, `STATIC_DIR=` (vuoto) |

Procedura con CLI Railway (`railway login`):
```bash
railway init --name fudatomo
railway add --database postgres
railway add --service fudatomo
railway service fudatomo
railway variables --set 'DATABASE_URL=${{Postgres.DATABASE_URL}}' --set FUDATOMO_DB=postgres --set STATIC_DIR=/app/static
railway up --detach          # build Docker (multi-stage) e deploy
railway domain               # genera il dominio pubblico del servizio
```
Ripetere per `backend-fudatomo` (senza `STATIC_DIR`, oppure `STATIC_DIR=` vuoto) e generare il relativo dominio.

- Railway assegna automaticamente sottodomini del tipo `<servizio>-production-<suffisso>.up.railway.app` (il suffisso è generato dalla piattaforma e non è scelto liberamente). Per URL esatti come `fudatomo.<tuodominio>` si collega un dominio personalizzato dalla scheda *Settings → Networking → Custom Domain*.
- L'app legge la porta da `PORT` (iniettata da Railway) e applica le migrazioni PostgreSQL + seed automaticamente al primo avvio.
- Il healthcheck è `GET /api/health` (configurato in `railway.json`).
- Una volta collegato il repository GitHub al servizio (dashboard Railway → *Source*), ogni push su `main` genera un nuovo deploy.
