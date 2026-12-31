#!/usr/bin/env bash
# Avvio semplificato di Fudatomo con Docker.
#
# Uso:
#   ./fudatomo-docker.sh up              avvia (SQLite, default) su http://localhost:8080
#   ./fudatomo-docker.sh up --postgres   avvia con PostgreSQL (usa POSTGRES_PASSWORD se impostata)
#   ./fudatomo-docker.sh down            arresta (i dati restano)
#   ./fudatomo-docker.sh logs            segue i log
#   ./fudatomo-docker.sh update          ricompila e riavvia mantenendo i dati
#   ./fudatomo-docker.sh status          stato e URL
#   PORT=8090 ./fudatomo-docker.sh up    porta personalizzata
set -euo pipefail
cd "$(dirname "$0")"

PORT="${PORT:-${FUDATOMO_PORT:-8080}}"
COMPOSE_FILE="docker-compose.yml"
ACTION="${1:-up}"
shift || true

for arg in "$@"; do
  case "$arg" in
    --postgres|--pg) COMPOSE_FILE="docker-compose.postgres.yml" ;;
  esac
done

compose() { FUDATOMO_PORT="$PORT" docker compose -f "$COMPOSE_FILE" "$@"; }

if ! docker info >/dev/null 2>&1; then
  echo "Docker non è in esecuzione o non è accessibile all'utente corrente." >&2
  echo "Avvia Docker Desktop / il servizio docker e riprova (oppure aggiungi l'utente al gruppo docker)." >&2
  exit 1
fi

case "$ACTION" in
  up|start)
    echo "▸ Build e avvio di Fudatomo ($COMPOSE_FILE) sulla porta $PORT…"
    compose up -d --build
    echo "▸ Attendo che il servizio sia pronto…"
    for _ in $(seq 1 30); do
      if curl -fsS "http://127.0.0.1:${PORT}/api/health" >/dev/null 2>&1; then
        echo "✓ Fudatomo è attivo: http://localhost:${PORT}"
        echo "  Dati SQLite nel volume Docker 'fudatomo_data'."
        exit 0
      fi
      sleep 1
    done
    echo "⚠ Il servizio non risponde ancora: controlla con  ./fudatomo-docker.sh logs" >&2
    exit 1
    ;;
  down|stop)
    compose down
    ;;
  logs)
    compose logs -f --tail=200
    ;;
  update)
    compose up -d --build --remove-orphans
    echo "✓ Aggiornato: http://localhost:${PORT}"
    ;;
  status|ps)
    compose ps
    echo "URL: http://localhost:${PORT}"
    ;;
  *)
    echo "Uso: $0 {up [--postgres]|down|logs|update|status}" >&2
    exit 2
    ;;
esac
