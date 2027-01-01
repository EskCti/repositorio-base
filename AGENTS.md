# AGENTS.md — Portfolio Hub (`portfolio-base`)

## 1. Visão do repositório

Monorepo **Rust full-stack** (Cargo workspace único) implementando o **Portfolio Hub**
(catálogo de projetos/equipes/tecnologias + vitrine das 24 entradas — 20 ideias + trilha
Modernização Protheus — com ponte para Protheus).

Topologia: **monólito modular** — um módulo por Bounded Context dentro de `crates/api`,
comunicação in-process via portas, referências por ID e Postgres com ownership de schema
por módulo (DEC-001). Banco único. Mobile Dioxus foi entregue no R1 (EP-100), a trilha
Protheus no Showcase no complemento (EP-106), o precificador Mercado Livre no MVP nº 1
(EP-107) e o Showcase imersivo no R1 (EP-108).

Fonte de verdade de planejamento/modelagem: `docs/planning/portfolio-base/` e
`docs/modeling/portfolio-base/`. O backlog canônico é `docs/planning/portfolio-base/backlog.md`
(EP-000..EP-004 + EP-100..EP-108).

## 2. Estado do projeto

- **EP-000 (bootstrap) implementado**: workspace, `shared-kernel`, `api` (`/health`), `web-leptos`
  (shell admin SSR), `mock-protheus`, docker dev/prod, CI/CD, migrations embutidas.
- **EP-001 Identity implementado (backend + web)**: `crates/api/src/modules/identity` (VOs, aggregate
  `User`, `RbacPolicy`, Argon2/JWT HS256 atrás de portas, endpoints `/api/auth/*`, `/api/me*`,
  `/api/users*`, migration `0002_identity_users.sql`) e web admin em
  `crates/web-leptos/src/features/identity` (login/logout, guards, usuários, perfil e senha).
- **EP-002 Catalog implementado (backend + web)**: `crates/api/src/modules/catalog` (aggregates
  `Project`/`Team`/`Technology`, vínculos N:N, listagem/filtro/paginação, dashboard de saúde,
  endpoints `/api/projects*`, `/api/teams*`, `/api/technologies*`, `/api/health-dashboard`; migrations
  `0003`..`0005`) e web admin em `crates/web-leptos/src/features/catalog` (dashboard, projetos,
  equipes, tecnologias).
- **EP-003 Showcase implementado (backend + web)**: `crates/api/src/modules/showcase`
  (VOs/aggregate `ShowcaseEntry`, `ShowcaseEntryRepository`/`ShowcaseReadRepository`,
  `SeedShowcaseUseCase` com `seed/ideas.json`, `UpdateShowcaseEntryUseCase`, queries públicas,
  endpoints `GET /api/showcase`, `GET /api/showcase/{idea}` **públicos** e
  `PUT /api/showcase/{idea}` com `AuthUser`; migration `0006_showcase_entries.sql`;
  runner dev `SHOWCASE_SEED_ON_BOOT=1`). O Catalog publica `ProjectLookupPort::project_exists`
  (`SqlxProjectLookupAdapter`). Web em `crates/web-leptos/src/features/showcase` (`/showcase`,
  `/showcase/{idea}` públicos; `/showcase/{idea}/edit` protegido). Pós-EP-106: 24 entradas
  (`1..=24`) com trilha `Portfolio`/`Protheus` (migration `0009_showcase_protheus_track.sql`),
  filtro `track` em `GET /api/showcase` e trilha pública `GET /api/protheus-track`.
- **EP-004 Enablers implementado**: `crates/api/src/openapi` consolida OpenAPI (Identity/Catalog/Showcase + Bearer JWT) com Swagger UI em `/docs` e JSON em `/api-docs/openapi.json`; `crates/api/src/telemetry` expõe `/metrics` (Prometheus, contadores por método/rota/status + duração) e aplica tracing estruturado + OTLP opcional (`OTEL_EXPORTER_OTLP_ENDPOINT`) em 100% das rotas via middleware/TraceLayer. PEND-005 fechada com métricas manuais. Testes em `crates/api/tests/observability_e2e.rs` (artefato `target/test-artifacts/observability-trace.jsonl`).
- **EP-101 Gateway (R1) implementado**: `crates/api/src/modules/gateway` expõe `GET /api/gateway/protheus/pedidos` e `/clientes` com Bearer JWT (`AuthUser`), ACL HTTP para o `mock-protheus` (`MOCK_PROTHEUS_URL`), rate limit em janela fixa por `sub` (`429` + `Retry-After`), cache GET com TTL (`X-Cache: HIT|MISS`, Redis via `REDIS_URL` ou fallback in-memory) e erros `502/503` no envelope `{errors:[...]}`. Rotas registradas no OpenAPI `/docs` e observadas pela telemetria global. Config em `.env.example`; e2e em `crates/api/tests/gateway_e2e.rs`.
- **EP-102 Bulk Process (R1) implementado (backend + web)**: `crates/api/src/modules/bulk` com upload multipart CSV/XML idempotente por SHA-256 (`POST /api/bulk/jobs` 202/200/400/413), listagem paginada/filtro (`GET /api/bulk/jobs`), detalhe e relatório paginado de erros (`/api/bulk/jobs/{id}[/errors]`), tudo com Bearer JWT (`AuthUser`). Parsers streaming CSV/XML com validação acumulada, persistência em chunks de 500, runner Tokio com semáforo (`BULK_WORKER_CONCURRENCY`), modo síncrono para E2E (`BULK_SYNC_PROCESSING`) e recuperação de jobs no boot (`reset_interrupted` + `list_unfinished`); migration `0007_bulk_jobs.sql`. Métricas `bulk_jobs_total`/`bulk_rows_processed_total` em `/metrics`, spans `bulk_job{job_id}` e rotas no OpenAPI `/docs`. Web em `crates/web-leptos/src/features/bulk` (`/bulk` upload/lista e `/bulk/{id}` detalhe com polling/erros). E2E em `crates/api/tests/bulk_e2e.rs`.
- **EP-103 Feature Flags (R1) implementado (backend + web)**: `crates/api/src/modules/flags` (VOs/aggregate `FeatureFlag`, avaliação determinística SHA-256, `FlagsPolicy` admin-only, portas/cache/repos sqlx, use cases `Create/Update/Archive/Get/List/ListHistory/Evaluate`) com endpoints `POST/GET /api/flags`, `GET/PUT /api/flags/{id}`, `POST /api/flags/{id}/archive`, `GET /api/flags/{id}/history` e `GET /api/flags/evaluate/{environment}/{key}` (Bearer JWT, `X-Cache: HIT|MISS`, `ApiError::Conflict` 409); migration `0008_feature_flags.sql` (`feature_flags` + `feature_flag_audit`); cache in-memory com TTL (`FLAGS_CACHE_TTL_SECONDS`) e invalidação em mutações; métricas `feature_flag_evaluations_total`/`feature_flags_changes_total` e OpenAPI `/docs`. Web em `crates/web-leptos/src/features/flags` (`/flags` lista/filtros/criação e `/flags/{id}` edição/arquivamento/histórico/simulador de avaliação). E2E em `crates/api/tests/flags_e2e.rs`.
- **EP-104 PDF (R1) implementado (backend + web)**: `crates/api/src/modules/pdf` (VOs/aggregate `PdfReport` com validação acumulada, layout A4 lazy com paginação/wrap/tabelas, writer PDF 1.4 próprio em streaming `PdfChunkStream` com `xref`/offsets reais e `Chunks ≤ PDF_CHUNK_BYTES`, fonte `CatalogPortfolioSource` sobre portas de leitura do Catalog) com endpoints `GET /api/pdf/reports/portfolio` e `POST /api/pdf/reports/custom` (Bearer JWT de qualquer papel, `application/pdf`, `Content-Disposition`/`no-store`/`nosniff`, sem `Content-Length`); config `PdfSettings` (`PDF_MAX_SECTIONS`, `PDF_MAX_ROWS`, `PDF_CHUNK_BYTES`), métricas `pdf_documents_generated_total`/`pdf_bytes_generated_total`, span `pdf_generate` e OpenAPI `/docs`. Web em `crates/web-leptos/src/features/pdf` (`/pdf` com download do portfólio e relatório customizado via `Blob`). E2E em `crates/api/tests/pdf_e2e.rs`.
- **EP-105 Observability (R1) implementado (backend + web)**: `crates/api/src/telemetry` evolui a observabilidade transversal com propagação W3C Trace Context (`traceparent` ingress/egress no Gateway + header `X-Trace-Id` em todas as respostas), logs `text|json` correlacionados (`LOG_FORMAT`), spans `http_request`/`gateway_protheus`/`bulk_job`/`flag_evaluate`/`flag_change`/`pdf_generate` com atributos e marcação de erro, histograma `http_request_duration_seconds` configurável (`METRICS_LATENCY_BUCKETS`), gauge `http_requests_in_flight`, `process_start_time_seconds`/`app_info` e OTel sempre ativo com exporter OTLP opcional e sampler (`OTEL_SAMPLE_RATIO`). Config `ObservabilitySettings`/`LogFormat` em `crates/api/src/config.rs`; web admin em `crates/web-leptos/src/features/observability` (`/observability` protegido com parser Prometheus, média/p95, rotas e contadores de negócio). E2E em `crates/api/tests/observability_e2e.rs` e `gateway_e2e.rs`.
- **EP-100 Mobile Dioxus (R1) implementado (mobile + endpoint Catalog)**: `crates/mobile-dioxus` (Dioxus 0.7.10, features padrão host sem renderer + `desktop`/`mobile`; Clean Architecture por feature `identity`/`catalog`/`showcase`; `ApiClient` tipado com `DUX_API_BASE_URL`, preservação de `{errors:[...]}`, retry GET 5xx/timeout, `204` no logout e invalidação em `401` autenticado; `SessionManager`/`AuthStore` em memória; `AppServices` composition root; telas Login/Perfil/Home/Projetos lista-detalhe-formulário/Showcase galeria-detalhe; rotas tipadas + guards reativos; render tests `dioxus-ssr` + E2E de contrato `tests/e2e_flows.rs` com stub Axum; gate de cobertura domain+application no CI e `scripts/check-mobile-boundaries.sh`). No Catalog, novo `GET /api/projects/{id}` (`AuthUser`, `ProjectOutDTO`, `404 {errors}`, OpenAPI e `catalog_e2e.rs`). Workflow nativo `mobile-native.yml` apenas manual/tag (`dx` 0.7.10, sem assinatura). Detalhes em `crates/mobile-dioxus/AGENTS.md`. Pós-EP-106: Showcase mobile valida `1..=24` e exibe `track` no detalhe.
- **EP-106 Trilha Modernização Protheus (complemento) implementado (backend + mock + web + mobile)**: `crates/api/src/modules/showcase` evoluído para 24 entradas (`1..=24`) com `ShowcaseTrack` (`Portfolio`/`Protheus`) imutável, `seed/ideas.json` com 24 entradas, migration `0009_showcase_protheus_track.sql` e filtro `track` em `GET /api/showcase`; trilha pública `GET /api/protheus-track` com 4 passos (`seed/protheus_track.json`: problema → método/skills Protheus → prova) compostos com as entradas `21..24`, mais prova viva via ACL HTTP (`HttpProtheusTrackProofAdapter`, `ProtheusTrackProofPort`) executando contrato, idempotência e erro fiscal no `mock-protheus` (`200` + `proof.status=Available|Unavailable`, nunca 500 por mock fora). `crates/mock-protheus` ganhou `POST /mock/protheus/pedidos` idempotente (`Idempotency-Key`, `201`/`200`+`Idempotent-Replay`/`409`/`400`) e `POST /mock/protheus/fiscal/validar` (`200`/`422`, `NCM`/`EAN`/`CSOSN` sempre da fonte). Web: página pública `/protheus` em `crates/web-leptos/src/features/protheus`, filtro de trilha no Showcase e item "Trilha Protheus" no shell. Mobile: ajuste mínimo `1..=24` + `track` no detalhe. E2E `showcase_e2e.rs`, `protheus_track_e2e.rs` e testes unitários do mock; OpenAPI `/docs` com `/api/protheus-track`; span `protheus_track_proof`.
- **EP-107 Precificador/Auditor Mercado Livre (MVP nº 1, complemento) implementado (backend + web)**: `crates/api/src/modules/ml_pricing` (VOs determinísticos em centavos/bps, aggregate `Offer`, `MarginCalculator`/`DivergencePolicy`, portas `OfferRepository`/`OfferReadRepository`/`OfferImportPort` e `MarketplaceCatalogPort` futura, use cases/queries `Create/Update/Delete/Simulate/Import` + `Get/List/ListDivergences`, repositórios sqlx e ACL CSV `CsvOfferImportSource`, migration `0010_ml_pricing_offers.sql`); endpoints `/api/pricing/offers*`, `/api/pricing/simulate`, `/api/pricing/import` (multipart CSV com `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS`) e `/api/pricing/divergences` com Bearer JWT (`AuthUser`, `admin`/`member`) e `{errors:[...]}`; OpenAPI tag `ml-pricing`, métricas `pricing_offers_changes_total`/`pricing_divergences_detected_total`/`pricing_import_rows_total` e spans `pricing_calculate`/`pricing_import`; web `crates/web-leptos/src/features/ml_pricing` (`/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences`, item "Precificador" no shell, `RequireAuth`); PEND-009..PEND-018 confirmadas em 2026-12-31; E2E `ml_pricing_e2e.rs` (fluxo crítico + contrato) e testes unitários/cobertura ≥95% domain+application.
- **EP-108 Showcase imersivo (complemento R1) implementado (backend + web)**: `crates/api/src/modules/showcase` evoluído com VOs de mídia/conteúdo rico (`MediaKind`/`MediaUrl`/`MediaAltText`/`MediaCaption`/`MediaThumbnailUrl`/`MediaAsset`/`MediaGallery`, `DetailedDescription`, `RepositoryLink`, `DemoLinkLabel`), `ShowcaseSettings` (`SHOWCASE_MEDIA_MAX_ITEMS` default 8, `SHOWCASE_MEDIA_MAX_URL_LEN` default 2048), aggregate com `details_md`/`repo_link`/`demo_link_label`/`media` e semântica “omitido preserva / vazio limpa”, migration `0011_showcase_media.sql` (`showcase_entry_media` com ordem/limite), cards com `cover_media_url`/`media_count` e detalhe com mídias ordenadas/descrição/links, OpenAPI e E2E `showcase_e2e.rs` (limite, erros acumulados, limpeza/preservação, OpenAPI). Web `crates/web-leptos/src/features/showcase` com `domain/state.rs` (carrossel/hover/editor puros), `LinkPreviewPopover` (site/GitHub, intenção/safe bridge/teclado/toque), modal imersivo sincronizado em `?quadro={idea}`, galeria com filtros em pills/tilt/spotlight/skeleton, detalhe rico e edição protegida com `MediaEditor`, além de CSS aurora/glassmorphism e `prefers-reduced-motion`; E2E/unitários verdes e cobertura Showcase domain+application ≥98% linhas.
- Estrutura-alvo de módulos: `crates/api/src/modules/<bc>/{domain,application,infrastructure,interfaces}`.

## 3. Mapa de módulos

| Caminho | Stack | Papel | Build/test | Porta |
|---|---|---|---|---|
| `crates/shared-kernel` | Rust (lib pura) | `DomainResult<T>`, `DomainErrors`, `Entity`, `ValueObject`, `UseCase` | `cargo test -p shared-kernel` | — |
| `crates/api` | Rust + Axum + sqlx | API REST, `AppState { db: PgPool }`, router raiz, `/health` | `cargo run -p api` / `cargo test -p api` | 4000 |
| `crates/web-leptos` | Rust + Leptos SSR + Tailwind v4 | Web admin/vitrine (shell, rotas, `/protheus` público) consumindo a API via HTTP | `cargo leptos watch` | 3000 |
| `crates/mobile-dioxus` | Rust + Dioxus 0.7 + reqwest | App mobile (Login/Perfil/Projetos/Showcase `1..=24`) consumindo a API via HTTP | `cargo test -p mobile-dioxus` / `cargo test -p mobile-dioxus --test e2e_flows` | — |
| `crates/mock-protheus` | Rust + Axum | Mock do ERP Protheus (`GET` pedidos/clientes, `POST` pedidos idempotente, `POST` fiscal/validar) | `cargo run -p mock-protheus` / `cargo test -p mock-protheus` | 4001 |
| `migrations/` | SQL (sqlx) | Migrations por módulo; embutidas no boot | `sqlx::migrate!` | — |

## 4. Onde cada informação mora

- **Backlog/tasks**: `docs/planning/portfolio-base/backlog.md` (dono das tasks, agents e prompts).
- **Modelo DDD**: `docs/modeling/portfolio-base/*` (estratégico, tático, notas operacionais/DEC-*).
- **Requisitos/NFR**: `docs/discovery/portfolio-base/{requirements,nfr}.md`.
- **Perfil de entrega/stack**: `docs/planning/portfolio-base/delivery-profile.md`.
- **Como** rodar/validar cada módulo: os `AGENTS.md` de cada crate (este arquivo + subpastas).
- **Convenções globais**: `.opencode/skills/skills-standards.md` (não duplicar aqui).

## 5. Assunto → Onde ler

| Assunto | Documento |
|---|---|
| Regras RN-001..RN-009 / RF-001..RF-014 | `docs/discovery/portfolio-base/requirements.md` |
| Decisões arquiteturais (DEC-001..016) e pendências | `docs/modeling/portfolio-base/ddd-operational-notes.md` §5/§6 |
| Tasks EP-000 (bootstrap) | `docs/planning/portfolio-base/backlog.md` §EP-000 |
| Contrato da API (futuro `/docs`) | EP-004 (utoipa) |
| Decisão PEND-006 (migrations) | §8 deste arquivo + `crates/api/AGENTS.md` |

## 6. Convenções globais

- Código/identificadores em **inglês**; UX/docs em português.
- Erros de domínio: `shared_kernel::DomainResult<T> = std::result::Result<T, DomainErrors>`,
  **acumulando a lista completa** (RN-008). Nunca redefinir `Result`.
- Camadas por BC: `domain → application → infrastructure → interfaces::http`; domínio sem
  Axum/sqlx. Deve haver testes; meta **≥95%** em domain+application.
- Tailwind CSS v4 no web; componentes em `presentation`/`pages` sem regra de negócio.

## 7. Fluxo de trabalho

`docs/planning` (backlog) → implementação inside-out por BC (`core-*-rs` → `backend-data-rs`
→ `backend-controller-rs` → `frontend-*-leptos`) → testes/coverage → CI verde.
EP-000 é o gate inicial (`cargo test -p shared-kernel` + `GET /health`=200 + CI).

### 7.1 Fluxo OpenSpec (propose/apply)

- `/opsx-propose`: siga `openspec/config.yaml` (`context`/`rules`) e leia
  `docs/modeling/portfolio-base/*` + `AGENTS.md` do crate afetado; carregue via skill tool
  `req-ddd-modeling` (e `architecture-assessment` quando avaliar arquitetura),
  `req-agile-planning` para as tasks e as skills Rust da stack por camada (`config-*`,
  `core-*-rs`, `backend-*-rs`, `frontend-*-leptos`, `core-dioxus-*`,
  `backend-dioxus-api-client-rs`, `test-*`).
- `specs` ficam no comportamento observável; `design.md` MUST registrar BCs,
  agregados/VOs/domain services, ports/adapters, direção de dependências DDD/Clean/Hexagonal,
  trade-offs e skills consultadas; `tasks.md` MUST seguir ordem inside-out e citar skill +
  agent por task, com testes/cobertura ≥95% domain+application/E2E/memory-check no fechamento.
- `/opsx-apply`: execute cada task com as skills indicadas e só conclua com o DoD verde.

## 8. Decisões de infraestrutura do bootstrap (EP-000)

- **PEND-006 — migrations embutidas**: usamos `sqlx::migrate!("../../migrations")` no boot
  (`crates/api/src/main.rs`), **sem** `sqlx-cli` e **sem** macros `query!` compile-time.
  Queries de negócio usarão `sqlx::query` em runtime. O path é relativo a `CARGO_MANIFEST_DIR`
  (`crates/api`), apontando para `migrations/` da raiz.
- **PEND-005 — métricas**: resolvida no EP-004 com registry Prometheus manual em `crates/api/src/telemetry/metrics.rs` (contadores por método/rota/status e duração), sem `axum-prometheus`. OTLP opcional por `OTEL_EXPORTER_OTLP_ENDPOINT` (no-op sem endpoint).
- **cargo-leptos 0.3+**: config do web em `[[workspace.metadata.leptos]]` na raiz; deps
  server-only do `web-leptos` ficam em `cfg(not(target_arch = "wasm32"))` e `uuid` usa
  feature `js` no wasm (senão o bundle hydrate não compila).
- **Mock Protheus**: crate isolado, sobe com `docker compose --profile dev up -d mock-protheus`.
- **Seed Showcase**: `seed/ideas.json` (20 ideias, `idea_number` 1..20 único) é aplicado no boot
  quando `SHOWCASE_SEED_ON_BOOT=1` via upsert idempotente por `idea_number` (`ON CONFLICT`).
- **Precificador ML (EP-107)**: `PRICING_IMPORT_MAX_BYTES` (default 2 MiB) e `PRICING_IMPORT_MAX_ROWS` (default 10.000) em `PricingSettings`/`PricingRuntime` no `AppState`; todas as rotas `/api/pricing/*` exigem `AuthUser` (`admin`/`member`, sem rotas públicas); dinheiro em centavos `i64` e percentual em bps `u32` (sem `f64`), dados fiscais opcionais sem default e importação CSV somente leitura/upsert por `code`.
- **Showcase imersivo (EP-108)**: `SHOWCASE_MEDIA_MAX_ITEMS` (default 8) e `SHOWCASE_MEDIA_MAX_URL_LEN` (default 2048) em `ShowcaseSettings` no `AppState`; mídias aceitam URL `https` ou caminho estático `/` sem `//`/`..`, vídeo exige pôster, `PUT /api/showcase/{idea}` mantém semântica omitido-preserva/vazio-limpa e erros acumulados; `PUT` continua exigindo `AuthUser` (401 sem token), sem novos endpoints; mídias são persistidas atomicamente em `showcase_entry_media` e o seed preserva conteúdo rico/mídias.
- **Identity/JWT**: `Settings::from_env` exige `JWT_SECRET` (sem default silencioso) e lê
  `JWT_TTL_MINUTES` (default 60). Claims `sub/role/exp` (DEC-010). Argon2/JWT vivem na infra,
  atrás das portas `PasswordHasher`/`TokenIssuer`; RBAC (`RbacPolicy`) é aplicado no handler/use case.

## 9. Skills disponíveis (deste repositório)

`config-*` (bootstrap/infra), `core-*-rs` (domínio/aplicação), `backend-data-rs`,
`backend-controller-rs`, `api-docs-rs`, `frontend-*-leptos`, `core-dioxus-*`,
`backend-dioxus-api-client-rs`, `config-mobile-dioxus-rs`, `config-dioxus-cicd-rs`,
`test-unit-rs`, `test-e2e-rs`, `test-dioxus-*`, `config-docker-rs`, `config-cicd-rs`,
`config-agents-md`, `openspec-*`, `git-organized-commits`.

## 10. Análise especialista

O projeto usa o fluxo `req-*`/`analyse/*` na fase de descoberta/modelagem
(`requirements-elicitation`, `nfr-specialist`, `req-ddd-modeling`, etc.). Use essas skills para
levantar/validar requisitos antes de alterar o backlog; não as use para escrever código.

## 11. Rastreamento de tarefas

Tracker externo **não configurado** neste bootstrap. A fonte canônica das tasks é o
`backlog.md` + OpenSpec `.md`. Para sincronizar Jira/GitHub futuramente, usar
`openspec-sync-issues` (Jira via MCP; GitHub via `gh`).

## 12. Definição de pronto (DoD)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov -p shared-kernel --summary-only --fail-under-lines 95   # domain do bootstrap
bash scripts/check-memory-rs.sh                                        # fechamento de épico
bash scripts/check-mobile-boundaries.sh                                # fronteiras domain/application do mobile
GET /health = 200
```

## 13. Comandos transversais

```bash
# Infra dev
docker compose up -d postgres redis
docker compose --profile dev up -d mock-protheus

# Backend
cp .env.example .env
cargo run -p api          # :4000  (/health)
cargo run -p mock-protheus # :4001 (/mock/protheus/*)

# Web (Leptos SSR)
npm install
npm run build:css         # Tailwind v4 → crates/web-leptos/style/output.css
cargo leptos build        # valida SSR + hydrate/wasm

# Mobile (Dioxus — EP-100)
cargo test -p mobile-dioxus                     # host, sem toolchain móvel
cargo test -p mobile-dioxus --test e2e_flows    # contrato contra stub HTTP
bash scripts/check-mobile-boundaries.sh         # domain/application sem Dioxus/reqwest
cargo leptos watch        # :3000

# Qualidade
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
