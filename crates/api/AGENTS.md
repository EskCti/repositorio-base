# AGENTS.md — `crates/api`

## Papel
API REST em Axum (`:4000`) — ponto de entrada HTTP do monólito modular. Concentra os
módulos por Bounded Context e o state compartilhado (`AppState { db: PgPool }`).

## Estado atual
Bootstrap pronto: `AppState { db: PgPool, auth: AuthConfig }`, router raiz, `GET /health` (200
`{"status":"ok"}` sem tocar o banco) e boot conectando Postgres + rodando migrations embutidas.
**EP-001 Identity (backend)** implementado em `modules/identity` (domain/application/infrastructure/
interfaces): VOs + `User`, `RbacPolicy`, portas `UserRepository`/`PasswordHasher`/`TokenIssuer`,
adapters Argon2/JWT HS256, endpoints `/api/auth/*`, `/api/me*`, `/api/users*` e migration
`0002_identity_users.sql`.
**EP-002 Catalog (backend)** implementado em `modules/catalog` (domain/application/infrastructure/
interfaces): aggregates `Project`/`Team`/`Technology`, VOs, portas de escrita/leitura, adapters sqlx
e endpoints `/api/projects*`, `/api/teams*`, `/api/technologies*`, `/api/health-dashboard` (Bearer via
`AuthUser`, DEC-018), com migrations `0003_catalog_projects`, `0004_catalog_teams` e
`0005_catalog_technologies`. A validação de owner usa o `UserDirectoryPort` publicado pelo Identity
(DEC-013). Pós-EP-100: `GET /api/projects/{id}` (`AuthUser`, `ProjectOutDTO` via
`GetProjectUseCase`, `404 {errors}`, `400` path inválido) expõe o detalhe/edição e está no OpenAPI.
**EP-003 Showcase (backend)** implementado em `modules/showcase` (domain/application/infrastructure/
interfaces): VOs + aggregate `ShowcaseEntry` (DEC-014), portas de escrita/leitura, adapters sqlx,
seed idempotente (`seed/ideas.json`, `SeedShowcaseUseCase`, runner `SHOWCASE_SEED_ON_BOOT=1`),
migration `0006_showcase_entries.sql` e endpoints `GET /api/showcase`, `GET /api/showcase/{idea}`
**públicos** e `PUT /api/showcase/{idea}` (Bearer via `AuthUser`, DEC-018). O Catalog publica
`ProjectLookupPort::project_exists` (`SqlxProjectLookupAdapter`). A web admin está em
`crates/web-leptos/src/features/{identity,catalog,showcase}`.
**EP-106 Trilha Modernização Protheus (complemento)** em `modules/showcase`: `IdeaNumber` agora
`1..=24`, VO `ShowcaseTrack` (`Portfolio`/`Protheus`) imutável no aggregate, seed com 24 entradas
(`seed/ideas.json`), migration `0009_showcase_protheus_track.sql` (coluna `track`, check `1..24`,
coerência trilha × ideia, índice), filtro `track` em `GET /api/showcase` e DTOs/read models com
`track`. Nova capability `protheus-track` no Showcase: `GET /api/protheus-track` **público**
retorna 4 passos de `seed/protheus_track.json` (problema → método/skills Protheus → prova)
complementados pelas entradas `21..24` + prova viva via `ProtheusTrackProofPort` /
`HttpProtheusTrackProofAdapter` (ACL HTTP ao `mock-protheus` com timeout de 3s e `traceparent`,
reutilizando `MOCK_PROTHEUS_URL` de `GatewaySettings`; indisponibilidade vira
`proof.status = "Unavailable"` com HTTP 200, nunca 500); span `protheus_track_proof`; OpenAPI
com `ProtheusTrackOutDTO`/sub-DTOs e descrições `1..=24`/`track`; E2E `protheus_track_e2e.rs`.
**EP-101 Gateway (R1)** implementado em `modules/gateway` (domain/application/infrastructure/interfaces): endpoints `GET /api/gateway/protheus/pedidos` e `/clientes` com Bearer JWT (`AuthUser`), ACL HTTP para o Protheus mock (`HttpProtheusAdapter`), rate limit em janela fixa por usuário (`GatewayStore` Redis via `REDIS_URL` ou `InMemoryGatewayStore`), cache GET com TTL e header `X-Cache`, erros `429/502/503` no `ApiError` compartilhado. Config `GatewaySettings`/`GatewayRuntime` no `AppState`; e2e `gateway_e2e.rs` sobe o mock em porta efêmera.
**EP-102 Bulk Process (R1)** implementado em `modules/bulk` (domain/application/infrastructure/interfaces): VOs, `BulkJob`/`BulkOrder`/`BulkRowError`, parsers streaming CSV/XML, repositórios sqlx (migration `0007_bulk_jobs.sql`), use cases `Create/Get/List/ListErrors/ProcessBulkJob`, runner `TokioBulkJobRunner` (semáforo, sync mode, recovery no boot) e endpoints `POST/GET /api/bulk/jobs`, `GET /api/bulk/jobs/{id}`, `GET /api/bulk/jobs/{id}/errors` com Bearer JWT, multipart (`DefaultBodyLimit` + `ApiError::PayloadTooLarge` 413), OpenAPI e métricas `bulk_jobs_total`/`bulk_rows_processed_total`. Config `BulkSettings`/`BulkRuntime` (`BULK_MAX_FILE_BYTES`, `BULK_MAX_ROWS`, `BULK_WORKER_CONCURRENCY`, `BULK_SYNC_PROCESSING`); e2e `bulk_e2e.rs`.
**EP-103 Feature Flags (R1)** implementado em `modules/flags` (domain/application/infrastructure/interfaces): VOs, aggregate `FeatureFlag`, avaliação determinística por bucket SHA-256, `FlagsPolicy` (admin-only nas mutações), auditoria com snapshot, portas `FeatureFlagRepository`/`FlagAuditRepository`/`FlagCachePort`, `InMemoryFlagCache` com TTL/invalidação, repositórios sqlx (migration `0008_feature_flags.sql`) e endpoints `POST/GET /api/flags`, `GET/PUT /api/flags/{id}`, `POST /api/flags/{id}/archive`, `GET /api/flags/{id}/history`, `GET /api/flags/evaluate/{environment}/{key}` com Bearer JWT, `X-Cache: HIT|MISS` e `ApiError::Conflict` (409). Config `FlagsSettings`/`FlagsRuntime` (`FLAGS_CACHE_TTL_SECONDS`), OpenAPI e métricas `feature_flag_evaluations_total`/`feature_flags_changes_total`; e2e `flags_e2e.rs`.
**EP-104 PDF (R1)** implementado em `modules/pdf` (domain/application/infrastructure/interfaces): VOs/aggregate `PdfReport` com validação acumulada (RN-008), layout A4 puro e lazy (`PageLayout`), writer PDF 1.4 próprio em streaming (`PdfWriter`/`PdfChunkStream`, fontes Helvetica/Helvetica-Bold, WinAnsi, `xref`/offsets reais, chunks ≤ `PDF_CHUNK_BYTES`), `CatalogPortfolioSource` sobre `HealthReadRepository`/`ProjectReadRepository`, use cases `GenerateCustomReportUseCase`/`GeneratePortfolioReportUseCase` e endpoints `GET /api/pdf/reports/portfolio` e `POST /api/pdf/reports/custom` com Bearer JWT (`AuthUser`), `application/pdf`, `Content-Disposition`/`Cache-Control: no-store`/`X-Content-Type-Options: nosniff` e `Body::from_stream` sem `Content-Length`. Config `PdfSettings`/`PdfRuntime` (`PDF_MAX_SECTIONS`, `PDF_MAX_ROWS`, `PDF_CHUNK_BYTES`), OpenAPI e métricas `pdf_documents_generated_total`/`pdf_bytes_generated_total`; sem migration (stateless); e2e `pdf_e2e.rs`.
**EP-004 Enablers** implementado em `openapi/` (OpenAPI consolidado + Swagger UI em `/docs`, JSON em `/api-docs/openapi.json`) e `telemetry/` (`/metrics` Prometheus com contadores por método/rota/status + duração, middleware de coleta e tracing OTel/OTLP opcional via `OTEL_EXPORTER_OTLP_ENDPOINT`; middleware de telemetria em todas as rotas). PEND-005 resolvida com métricas manuais.
**EP-105 Observability (R1)** implementado em `telemetry/` (`trace_context` W3C + task-local, `spans::record_error`, middleware único `track_metrics` com span HTTP/`X-Trace-Id`/in-flight/histograma, `otel::init` com SDK OTel sempre ativo + OTLP opcional/sampler, logs `LOG_FORMAT=text|json`) e `config.rs` (`ObservabilitySettings`, `LogFormat`); propagação `traceparent` no `HttpProtheusAdapter` e spans `gateway_protheus`/`bulk_job`/`flag_evaluate`/`flag_change`/`pdf_generate` com atributos/erro. `/metrics` expõe `http_request_duration_seconds` (histogram), `http_requests_in_flight`, `process_start_time_seconds` e `app_info`. Config `LOG_FORMAT`, `METRICS_LATENCY_BUCKETS`, `OTEL_SAMPLE_RATIO`, `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_SERVICE_NAME`; e2e `observability_e2e.rs` e `gateway_e2e.rs`.

**EP-107 Precificador ML (BC-04 `ml-pricing`)** implementado em `modules/ml_pricing` (domain/application/infrastructure/interfaces): VOs determinísticos (`OfferId`, `OfferCode`, `ProductTitle`, `Money`/`SupplierCost`/`SalePrice` em centavos `i64`, `BasisPoints`/`TargetMargin` em bps `u32`, `MarketplaceFee`, `ShippingCost`, `TaxData` sem default), aggregate `Offer`, domain services `MarginCalculator` e `DivergencePolicy`, eventos internos, portas `OfferRepository`/`OfferReadRepository`/`OfferImportPort` (+ `MarketplaceCatalogPort` futura sem adapter), use cases `Create/Update/Delete/Simulate/Import` e queries `Get/ListOffers/ListDivergences`, repositórios sqlx e `CsvOfferImportSource`, migration `0010_ml_pricing_offers.sql` (`ml_pricing_offers`), endpoints `/api/pricing/offers*`, `/api/pricing/simulate`, `/api/pricing/import` (multipart CSV; 413/400 por `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS`), `/api/pricing/divergences` com `AuthUser` e `{errors:[...]}`; OpenAPI tag `ml-pricing`, métricas `pricing_offers_changes_total`/`pricing_divergences_detected_total`/`pricing_import_rows_total`, spans `pricing_calculate`/`pricing_import` e e2e `ml_pricing_e2e.rs`. Config `PricingSettings`/`PricingRuntime` no `AppState`.
**EP-108 Showcase imersivo (complemento R1)** implementado em `modules/showcase`: novos VOs de mídia/conteúdo rico (`MediaKind`, `MediaUrl`, `MediaAltText`, `MediaCaption`, `MediaThumbnailUrl`, `MediaAsset`, `MediaGallery`, `DetailedDescription`, `RepositoryLink`, `DemoLinkLabel`) com `DomainErrors` acumulados; aggregate `ShowcaseEntry` com `details_md`/`repo_link`/`demo_link_label`/`media` e métodos `change_*`/`replace_media`; `ShowcaseSettings` (`SHOWCASE_MEDIA_MAX_ITEMS` default 8, `SHOWCASE_MEDIA_MAX_URL_LEN` default 2048); DTOs/projeções com `media[]`, `cover_media_url` e `media_count`; `UpdateShowcaseEntryUseCase` aplica “omitido preserva / vazio limpa” e injeta settings; repositórios sqlx persistem mídias atomicamente e leem capa/contagem/detalhe ordenado; migration `0011_showcase_media.sql` (`showcase_entries` + `showcase_entry_media` com unique `(idea_number, position)`, checks e FK cascade); endpoints existentes atualizados (sem novos endpoints), OpenAPI e E2E `showcase_e2e.rs` (erros acumulados, limite, limpeza/preservação, 401/404, re-seed, contrato). Cobertura `showcase/{domain,application}` 98,83% linhas/99,33% regiões.

## Stack e versões
Rust 2021 · Axum 0.8 · Tokio · sqlx 0.8 (Postgres, runtime-tokio, migrate) · tracing ·
argon2 0.5 · jsonwebtoken 9 (HS256) · chrono · utoipa 5.

## Layout e alvo por BC
```
src/
├── main.rs            # boot: env, Settings, telemetry::init, PgPool, migrate!, seed, serve
├── lib.rs             # AppState { db, auth, ... } + router() (merge + telemetria) + teste do /health
├── config.rs          # Settings::from_env (DATABASE_URL, JWT_SECRET, ...) + ObservabilitySettings/LogFormat
├── openapi/           # EP-004: agregador OpenAPI + Swagger UI (/docs, /api-docs/openapi.json)
├── telemetry/         # EP-004/EP-105: trace_context W3C, spans, métricas Prometheus (/metrics), OTel
└── modules/
    ├── health/        # GET /health
    ├── identity/      # EP-001 (BC-03)
    │   ├── domain/        # value_objects, User, ports (repo/hasher/token/directory), rbac, events
    │   ├── application/   # DTOs, use cases, queries, fakes de teste
    │   ├── infrastructure/# UserSqlxRepository, Argon2Hasher, JwtTokenIssuer, SqlxUserDirectoryAdapter
    │   └── interfaces/http# routes, handlers, AuthUser (extractor), ApiError
    ├── catalog/       # EP-002 (BC-01)
    │   ├── domain/        # Project/Team/Technology, VOs, ports (inclui ProjectLookupPort), events
    │   ├── application/   # DTOs, use cases, queries (list/dashboard), fakes
    │   ├── infrastructure/# repos sqlx (project/team/technology + read models + project lookup)
    │   └── interfaces/http# routes, handlers, utoipa
    ├── showcase/      # EP-003 + EP-106 (BC-02)
    │   ├── domain/        # ShowcaseEntry/VOs (ShowcaseTrack, IdeaNumber 1..=24), protheus_track (catálogo/prova), ports (inclui ProtheusTrackProofPort), events
    │   ├── application/   # DTOs, Seed 24/Update/List/Get, GetProtheusTrackQuery, fakes
    │   ├── infrastructure/# ShowcaseSqlxRepository, ShowcaseReadSqlxRepository, HttpProtheusTrackProofAdapter (ACL)
    │   └── interfaces/http# routes (showcase + /api/protheus-track), handlers, utoipa
    ├── gateway/       # EP-101 (R1)
        ├── domain/        # Order/Customer (contrato interno), portas Protheus/cache/rate limit
        ├── application/   # DTOs, políticas de chave/janela e use cases de consulta
        ├── infrastructure/# HttpProtheusAdapter (ACL), stores Redis/in-memory
        └── interfaces/http# routes, handlers (X-Cache/429/502/503), utoipa
    ├── bulk/          # EP-102 (R1)
    │   ├── domain/        # VOs Bulk, BulkJob/BulkOrder/BulkRowError, portas e parsers
    │   ├── application/   # DTOs, Create/Get/List/ListErrors/ProcessBulkJob use cases
    │   ├── infrastructure/# parsers CSV/XML, repos sqlx, TokioBulkJobRunner
    │   └── interfaces/http# multipart upload + consultas (413/400/401/404), utoipa
    ├── flags/         # EP-103 (R1)
    │   ├── domain/        # VOs Flag*, FeatureFlag, avaliação determinística, FlagsPolicy, portas
    │   ├── application/   # DTOs, Create/Update/Archive/Get/List/ListHistory/Evaluate use cases
    │   ├── infrastructure/# InMemoryFlagCache + repos sqlx (feature_flags, feature_flag_audit)
    │   └── interfaces/http# rotas /api/flags (409/403/400/X-Cache), utoipa
    ├── pdf/           # EP-104 (R1)
    │   ├── domain/        # VOs PdfReport, layout lazy A4 e porta PortfolioReportSource
    │   ├── application/   # DTOs, GenerateCustom/GeneratePortfolioReport use cases
    │   ├── infrastructure/# PdfWriter/PdfChunkStream (PDF 1.4) + CatalogPortfolioSource
    │   └── interfaces/http# rotas /api/pdf/reports/{portfolio,custom} (streaming), utoipa
    └── ml_pricing/    # EP-107 (BC-04, MVP complemento)
        ├── domain/        # VOs, Offer, MarginCalculator, DivergencePolicy, events, portas
        ├── application/   # DTOs, use cases (CRUD/Simulate/Import) e queries CQRS
        ├── infrastructure/# SqlxOfferRepository, SqlxOfferReadRepository, CsvOfferImportSource
        └── interfaces/http# rotas /api/pricing/* (AuthUser, 400/401/404/409/413), utoipa
```

## Comandos
```bash
cp ../.env.example .env
docker compose up -d postgres redis
cargo run -p api               # :4000
cargo test -p api
# E2E real (exige Postgres): exporte DATABASE_URL antes
DATABASE_URL=postgres://postgres:postgres@localhost:5432/portfolio_base cargo test -p api --test identity_e2e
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
- JWT: `JWT_SECRET` obrigatório (sem default) e `JWT_TTL_MINUTES` (default 60); Bearer com claims
  `sub/role/exp` (DEC-010). Hash/JWT ficam em `infrastructure`, atrás de `PasswordHasher`/`TokenIssuer`.
- RBAC (`RbacPolicy`) é aplicado no handler e no use case — nunca no cliente (DEC-008/RN-006).
- `AppState` é o container de dependências transversais; **não** injetar `Arc<dyn Repo>` por módulo.
- `/docs`, `/api-docs/openapi.json`, `/metrics` e `/health` são públicos; métricas usam `MatchedPath` (fallback `unmatched`) para baixa cardinalidade.
- Gateway (R1): `MOCK_PROTHEUS_URL` (default `http://localhost:4001`), `REDIS_URL` opcional (sem Redis usa store in-memory), `GATEWAY_RATE_LIMIT_MAX` (60), `GATEWAY_RATE_LIMIT_WINDOW_SECONDS` (60), `GATEWAY_CACHE_TTL_SECONDS` (30); ACL nunca expõe campos brutos do Protheus.
- Showcase (EP-106): `idea` aceita `1..=24`; entradas `1..=20` = `Portfolio`, `21..=24` = `Protheus` (trilha imutável, `track` definido no seed e não editável no `PUT`); `GET /api/showcase` filtra por `release`/`status`/`track`; `GET /api/protheus-track` é público e executa a prova viva sem cache contra o mock usando `MOCK_PROTHEUS_URL` (contrato, idempotência `201→200`, fiscal `422`), sempre respondendo 200 com `proof.status=Available|Unavailable`; `seed/protheus_track.json` é o catálogo curado dos 4 passos (skills Protheus); `MOCK_PROTHEUS_URL` não tem nova variável.
- Showcase imersivo (EP-108): `SHOWCASE_MEDIA_MAX_ITEMS` (default 8) e `SHOWCASE_MEDIA_MAX_URL_LEN` (default 2048) em `ShowcaseSettings`; mídia aceita `https` ou caminho `/` sem `//`/`..`, vídeo exige pôster, ordem normalizada; `details_md`/`repo_link`/`demo_link_label`/`media` seguem “omitido preserva / vazio limpa”; `cover_media_url` = primeira foto ou pôster do primeiro vídeo; `PUT /api/showcase/{idea}` mantém `AuthUser` (401) e `{errors:[...]}`; persistência de mídias é atômica via `showcase_entry_media`.
- Bulk Process (R1): `BULK_MAX_FILE_BYTES` (10 MiB), `BULK_MAX_ROWS` (100000), `BULK_WORKER_CONCURRENCY` (2), `BULK_SYNC_PROCESSING` (false); upload multipart campo `file`, idempotência `(uploaded_by, file_sha256)`, inserts em chunks de 500, limpeza de filhos antes de reprocessar e `content` descartado ao finalizar.
- PDF (R1): `PDF_MAX_SECTIONS` (50), `PDF_MAX_ROWS` (1000 linhas de tabela), `PDF_CHUNK_BYTES` (8192); writer PDF 1.4 sem dependência externa, streaming página a página (sem `Content-Length`), layout A4 determinístico, `PDF` reutiliza as portas de leitura do Catalog e não possui migration/schema.
- Observability (EP-105): `LOG_FORMAT=text|json`, `METRICS_LATENCY_BUCKETS` (segundos crescentes), `OTEL_SAMPLE_RATIO` (0..=1, default 1.0), `OTEL_EXPORTER_OTLP_ENDPOINT` opcional (no-op sem endpoint) e `OTEL_SERVICE_NAME` (default `portfolio-api`); `traceparent` W3C é aceito/repassado e toda resposta traz `X-Trace-Id`; `http_request_duration_seconds` é histograma (mudança de `summary` no EP-004).
- Feature Flags (R1): `FLAGS_CACHE_TTL_SECONDS` (30; `0` desativa o cache); chave única `(environment, flag_key)`, mutações admin-only (`FlagsPolicy`), `key`/`environment` imutáveis, arquivada não edita/desarquiva, avaliação determinística `SHA-256("{env}:{key}:{subject}")[0..8] % 100 < rollout`, `FlagNotFound` é 200/false e cada mutação grava snapshot em `feature_flag_audit`.
- Precificador ML (EP-107): `PRICING_IMPORT_MAX_BYTES` (2 MiB) e `PRICING_IMPORT_MAX_ROWS` (10.000); `ml_pricing_offers` com `code` único e fiscais `NULL`; cálculo em centavos/bps com `i128`/half-up (sem `f64`); erros `{errors:[...]}`, OpenAPI `ml-pricing`, métricas `pricing_*` e spans `pricing_calculate`/`pricing_import`.
- Domínio sem Axum/sqlx; adapters vivem em `infrastructure/`.

## Limites
Não implementar regra de negócio no handler; orquestrar via use cases. Não fazer join
cross-BC (referências por ID + portas).

## Skills aplicáveis
`backend-controller-rs`, `backend-data-rs`, `config-sqlx-rs`, `core-*-rs`, `api-docs-rs`,
`test-unit-rs`, `test-e2e-rs`, `config-new-module-rs`.
