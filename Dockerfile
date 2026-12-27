# ============================================================
# API Axum (:4000) — imagem de produção multi-stage.
# RNF-012: bases multi-arch (amd64/arm64) — build com:
#   docker buildx build --platform linux/amd64,linux/arm64 -t portfolio-api .
# ============================================================
FROM rust:1-bookworm AS builder
WORKDIR /workspace

RUN apt-get update \
  && apt-get install -y --no-install-recommends pkg-config libssl-dev \
  && rm -rf /var/lib/apt/lists/*

# Manifests + lock + migrations (o macro `sqlx::migrate!` embute os SQL em
# compile-time a partir de `crates/api/../../migrations`).
COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY seed ./seed
COPY crates/shared-kernel/Cargo.toml crates/shared-kernel/Cargo.toml
COPY crates/api/Cargo.toml crates/api/Cargo.toml
COPY crates/web-leptos/Cargo.toml crates/web-leptos/Cargo.toml
COPY crates/mobile-dioxus/Cargo.toml crates/mobile-dioxus/Cargo.toml
COPY crates/mock-protheus/Cargo.toml crates/mock-protheus/Cargo.toml

# Stubs para cachear dependências antes do código real.
RUN mkdir -p crates/shared-kernel/src crates/api/src crates/web-leptos/src crates/mobile-dioxus/src crates/mock-protheus/src \
  && printf 'pub fn placeholder() {}\n' > crates/shared-kernel/src/lib.rs \
  && printf 'fn main() {}\n' > crates/api/src/main.rs \
  && printf '' > crates/web-leptos/src/lib.rs \
  && printf 'fn main() {}\n' > crates/web-leptos/src/main.rs \
  && printf 'pub fn placeholder() {}\n' > crates/mobile-dioxus/src/lib.rs \
  && printf 'fn main() {}\n' > crates/mobile-dioxus/src/main.rs \
  && printf 'pub fn placeholder() {}\n' > crates/mock-protheus/src/lib.rs \
  && printf 'fn main() {}\n' > crates/mock-protheus/src/main.rs

RUN cargo build --release -p api --locked

# Código real.
COPY crates ./crates

RUN find crates -name '*.rs' -exec touch {} +

RUN cargo build --release -p api --locked

# ------------------------------------------------------------
FROM debian:bookworm-slim AS runner
WORKDIR /app

RUN apt-get update \
  && apt-get install -y --no-install-recommends curl ca-certificates libssl3 \
  && rm -rf /var/lib/apt/lists/* \
  && groupadd -r app && useradd -r -g app -d /app app

COPY --from=builder /workspace/target/release/api /app/api

USER app
EXPOSE 4000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://localhost:4000/health >/dev/null || exit 1

ENTRYPOINT ["/app/api"]
