# AGENTS.md — `crates/api`

## Papel
API REST em Axum (`:4000`) — ponto de entrada HTTP do monólito modular. Concentra os
módulos por Bounded Context e o state compartilhado (`AppState { db: PgPool }`).

## Estado atual
Bootstrap pronto: `AppState`, router raiz, `GET /health` (200 `{"status":"ok"}` sem tocar o
banco) e boot conectando Postgres + rodando migrations embutidas. `modules/` ainda só tem
`health`; `catalog`/`showcase`/`identity` entram em EP-001..EP-003.

## Stack e versões
Rust 2021 · Axum 0.8 · Tokio · sqlx 0.8 (Postgres, runtime-tokio, migrate) · tracing.

## Layout e alvo por BC
```
src/
├── main.rs            # boot: env, tracing, PgPool, migrate!, serve
├── lib.rs             # AppState + router() + teste do /health
├── config.rs          # Settings::from_env (BIND_ADDR, DATABASE_URL)
└── modules/
    └── health/        # GET /health
    # <bc>/{domain,application,infrastructure,interfaces} (EP-001+)
```

## Comandos
```bash
cp ../.env.example .env
docker compose up -d postgres redis
cargo run -p api               # :4000
cargo test -p api
curl -fsS http://localhost:4000/health
```

## Definição de pronto
- `cargo build -p api` e `cargo test -p api` verdes; `/health` = 200.
- `cargo clippy --workspace --all-targets -- -D warnings` limpo.
- Migrations aplicadas no boot sem `sqlx-cli`.

## Convenções e decisões
- **PEND-006**: `sqlx::migrate!("../../migrations")` embutido (path relativo a
  `CARGO_MANIFEST_DIR` = `crates/api`). Sem `cargo sqlx prepare`/`query!`; use `sqlx::query`
  em runtime.
- Erros de domínio → HTTP `{ "errors": [...] }` (RN-008).
- `AppState` é o container de dependências transversais; **não** injetar `Arc<dyn Repo>` por módulo.
- Domínio sem Axum/sqlx; adapters vivem em `infrastructure/`.

## Limites
Não implementar regra de negócio no handler; orquestrar via use cases. Não fazer join
cross-BC (referências por ID + portas).

## Skills aplicáveis
`backend-controller-rs`, `backend-data-rs`, `config-sqlx-rs`, `core-*-rs`, `api-docs-rs`,
`test-unit-rs`, `test-e2e-rs`, `config-new-module-rs`.
