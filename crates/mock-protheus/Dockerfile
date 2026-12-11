# Mock Protheus (Axum, :4001) — ambiente de demonstração (RF-014/DEC-009).
# Sem credenciais reais: apenas dados estáticos.
FROM rust:1-bookworm AS builder
WORKDIR /workspace

RUN apt-get update \
  && apt-get install -y --no-install-recommends pkg-config \
  && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations

RUN cargo build --release -p mock-protheus --locked

FROM debian:bookworm-slim AS runner
WORKDIR /app

RUN apt-get update \
  && apt-get install -y --no-install-recommends curl ca-certificates \
  && rm -rf /var/lib/apt/lists/* \
  && groupadd -r app && useradd -r -g app -d /app app

COPY --from=builder /workspace/target/release/mock-protheus /app/mock-protheus

USER app
EXPOSE 4001

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
  CMD curl -fsS http://localhost:4001/mock/protheus/pedidos >/dev/null || exit 1

ENTRYPOINT ["/app/mock-protheus"]
