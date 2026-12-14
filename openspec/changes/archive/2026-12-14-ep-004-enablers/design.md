## Context

Ver `proposal.md` — Why. O projeto já usa `utoipa` 5 em DTOs/handlers de Identity, Catalog e Showcase, `tracing`/`tracing-subscriber` no boot e `tower-http` (feature `trace`) no workspace. O `AppState` atual é `{ db: PgPool, auth: AuthConfig }` e o roteador raiz faz merge dos routers de health/identity/catalog/showcase. PEND-005 (métricas: `axum-prometheus` vs manual) ainda está aberta.

## Goals / Non-Goals

**Goals:**
- Publicar OpenAPI consolidado e Swagger UI em `/docs` sem duplicar contratos já anotados nos BCs.
- Medir todas as rotas HTTP com contadores Prometheus por método/rota/status e expor `/metrics`.
- Emitir spans estruturados por requisição com exportação OTel OTLP opcional, no-op sem coletor.
- Manter `AppState` e os contratos HTTP dos BCs inalterados; não introduzir regra de negócio em enablers.

**Non-Goals:**
- Backend de traces/métricas (Jaeger, Prometheus server, Grafana), alertas ou SLOs.
- Autenticação em `/docs`, `/metrics` ou `/health`.
- Métricas de domínio por use case (apenas métricas HTTP transversais).

## Decisions

- **OpenAPI aggregator em `crates/api/src/openapi/`**: `ApiDoc` com `#[derive(OpenApi)]` registrando os handlers já anotados (`#[utoipa::path]`) e os schemas DTO de Identity/Catalog/Showcase + `ErrorResponse`. Um `SecurityAddon` (`utoipa::Modify`) adiciona o esquema `bearer_auth` (HTTP bearer/JWT, claims `sub/role/exp`). `SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi())` é mergeado no router raiz. Alternativa descartada: gerar JSON manualmente (perde derivação dos DTOs e drift).
- **Métricas manuais (fecha PEND-005)**: `crates/api/src/telemetry/metrics.rs` com registry global (`LazyLock`) protegido por `Mutex<BTreeMap<Key, Counter>>`, chave `(method, route_template, status)` e contador + soma de duração. Middleware `axum::middleware::from_fn` lê `MatchedPath` (fallback `"unmatched"`) para evitar alta cardinalidade em paths dinâmicos, mede latência com `Instant` e incrementa após `next.run`. `/metrics` renderiza texto Prometheus (`http_requests_total{method="GET",route="/health",status="200"} N` e soma/count de duração). Alternativa descartada: `axum-prometheus` (dependência pesada e acoplamento de versão com Axum 0.8 para um requisito simples de contadores por rota).
- **Tracing/OpenTelemetry**: `TraceLayer::new_for_http()` aplicado globalmente emite span por requisição (method/path/status/duração); middleware de métricas registra evento estruturado da requisição. `telemetry::init_tracing()` substitui a inicialização atual no `main.rs`: camada `fmt` + camada `tracing-opentelemetry` somente quando `OTEL_EXPORTER_OTLP_ENDPOINT` estiver definido (exportador OTLP via HTTP), usando `OTEL_SERVICE_NAME` (default `portfolio-api`). Sem endpoint, o subscriber é apenas `fmt`/no-op OTel, sem erro nem tentativa de rede.
- **`AppState` inalterado**: registry de métricas é global (transversal) e `/metrics` é handler do enabler; isso evita alterar os construtores de `AppState` em todos os testes/E2E e mantém o contrato `{ db, auth }`.
- **Ordem de layers**: `router()` mergeia health + identity + catalog + showcase + telemetry + openapi e aplica `.layer(from_fn(track_metrics))` e `.layer(TraceLayer::new_for_http())`, garantindo 100% das rotas observadas, inclusive 404 (fallback `unmatched`).
- **Testes**: unitários de `MetricsRegistry`/render e do `ApiDoc` (documento contém paths e security scheme); E2E `observability_e2e.rs` (sem Postgres obrigatório) sobe o router via `tower::ServiceExt`, chama `/health`, `/api/showcase`, `/docs`, `/api-docs/openapi.json` e `/metrics`, valida 200/JSON/contadores por rota e pode escrever artefato `target/test-artifacts/observability-trace.jsonl` com eventos de trace capturados via layer de subscriber customizado.
- **CI**: `cargo test --workspace` já roda o E2E; adicionar upload de artefato `observability-trace` e manter o job `memory-check` existente.

## Risks / Trade-offs

- **Versões de crates OTel/Swagger UI compatíveis com Axum 0.8/utoipa 5** → fixar versões majors compatíveis no workspace e validar `cargo build`/`cargo leptos build` antes de finalizar.
- **Cardinalidade de métricas** → usar `MatchedPath` (template) em vez de URI bruta e agrupar rotas desconhecidas em `"unmatched"`.
- **Exportação OTel em dev/CI** → default sem endpoint (no-op) para não gerar timeouts/ruídos; OTLP habilitado explicitamente por env.
- **Estado global de métricas em testes** → expor `reset()` para testes e evitar assertivas sobre valores absolutos (assertar presença/labels e deltas).
- **TraceLayer + middleware duplicando spans** → manter um span por requisição no `TraceLayer` e evento estruturado no middleware de métricas, sem criar spans extras desnecessários.
