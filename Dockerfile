# ---- 1. Build del frontend React + TypeScript (PWA) ----
FROM node:22-alpine AS frontend
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json* ./
RUN npm ci --no-audit --no-fund
COPY frontend/ ./
RUN npm run build

# ---- 2. Build del backend Rust ----
FROM rust:1-bookworm AS backend
WORKDIR /app
COPY backend/Cargo.toml backend/Cargo.lock* ./
COPY backend/src ./src
COPY backend/migrations ./migrations
COPY backend/assets ./assets
COPY backend/tests ./tests
RUN cargo build --release --bin fudatomo

# ---- 3. Immagine di runtime ----
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/target/release/fudatomo /usr/local/bin/fudatomo
COPY --from=frontend /app/frontend/dist /app/static
ENV HOST=0.0.0.0 \
    PORT=8080 \
    STATIC_DIR=/app/static
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s \
    CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1
CMD ["fudatomo", "serve"]
