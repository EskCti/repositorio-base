## 1. US-040 — OpenAPI consolidado em `/docs`

- [x] 1.1 Adicionar `utoipa-swagger-ui` e dependências OpenTelemetry ao workspace/`api` e verificar `cargo build -p api`
- [x] 1.2 Criar `crates/api/src/openapi` com `ApiDoc` (`#[derive(OpenApi)]`) registrando handlers/schemas de Identity, Catalog e Showcase e `SecurityAddon` bearer; verificar testes unitários do documento
- [x] 1.3 Expor `/docs` (Swagger UI) e `/api-docs/openapi.json` no router raiz; verificar `GET /docs` e JSON acessíveis sem token
- [x] 1.4 Criar e2e de documentação validando paths de Identity/Catalog/Showcase e `components.securitySchemes.bearer_auth`; verificar `cargo test -p api --test observability_e2e`

## 2. US-041 — Observability (`/health`, `/metrics`, OTel)

- [x] 2.1 Implementar `MetricsRegistry` (contadores por método/rota/status + duração, render Prometheus, reset de teste) e testes unitários; verificar `cargo test -p api --lib telemetry`
- [x] 2.2 Implementar middleware de métricas com `MatchedPath` (fallback `unmatched`) e handler `GET /metrics` público; verificar testes do middleware/handler
- [x] 2.3 Aplicar middleware de métricas e `TraceLayer::new_for_http()` em 100% das rotas do router raiz; verificar que respostas existentes não mudam
- [x] 2.4 Implementar `telemetry::init_tracing` com `fmt` + OpenTelemetry OTLP opcional via `OTEL_EXPORTER_OTLP_ENDPOINT` (no-op sem endpoint) e usar no `main.rs`; verificar build/boot sem coletor
- [x] 2.5 Criar e2e de observabilidade (`/health` 200, `/metrics` com contadores por rota, 404 contado como `unmatched`) e artefato de trace em `target/test-artifacts/observability-trace.jsonl`; verificar teste
- [x] 2.6 Atualizar CI para validar/publicar artefato de trace e manter memory-check; verificar YAML e execução local dos comandos

## 3. Fechamento EP-004

- [x] 3.1 Garantir cobertura ≥95% em domain+application do gate atual (incluindo novos módulos ignorados de infra/interfaces); verificar `cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95`
- [x] 3.2 Rodar `bash scripts/check-memory-rs.sh`; verificar saída PASS (LeakSanitizer)
- [x] 3.3 Atualizar `AGENTS.md` (raiz, `crates/api`), backlog (US-040/US-041) e `ddd-operational-notes.md` (fechar PEND-005 com métricas manuais); verificar docs
- [x] 3.4 Rodar DoD completo (`fmt`, `clippy -D warnings`, `test --workspace`, `cargo leptos build`) e validar OpenSpec `--strict`
