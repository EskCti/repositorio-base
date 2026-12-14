## Why

O MVP do Portfolio Hub já expõe os BCs Identity, Catalog e Showcase, mas ainda não entrega os **enablers transversais** prometidos no plano mestre: não há contrato OpenAPI consolidado em `/docs` (RF-012) nem telemetria operacional com métricas Prometheus e traces OpenTelemetry em todas as rotas HTTP (RF-013/RNF-008). Sem eles, consumidores não têm contrato navegável e a operação não consegue observar latência/erros por rota.

## What Changes

- Criar o agregador OpenAPI em `crates/api/src/openapi` com `#[derive(OpenApi)]` registrando schemas e handlers de Identity, Catalog e Showcase, segurança Bearer (`sub/role/exp`) e Swagger UI em `/docs` (JSON em `/api-docs/openapi.json`).
- Expor `/metrics` em formato Prometheus com contadores por método/rota/status (`http_requests_total`) e duração agregada, atualizados por middleware Tower aplicado a 100% das rotas.
- Adicionar tracing estruturado em todas as rotas via `tower-http::trace::TraceLayer` + ponte OpenTelemetry (`tracing-opentelemetry`/`opentelemetry`), com exportação OTLP opcional via env (no-op em dev/testes sem coletor).
- Manter `/health` público, rápido e sem dependência de banco; `/docs` e `/metrics` públicos para consulta/scraping.
- Estender testes (unitários do agregador/registry + E2E de `/docs`, `/health` e `/metrics`) e atualizar CI para validar os enablers e publicar artefato de trace do teste.
- Documentar decisão de métricas manuais (fecha PEND-005) e atualizar `AGENTS.md`/backlog/OpenSpec ao final.

## Capabilities

### New Capabilities
- `api-docs`: contrato OpenAPI consolidado dos BCs Identity/Catalog/Showcase e Swagger UI em `/docs`.
- `observability`: health check, métricas Prometheus por rota em `/metrics` e traces/spans em 100% das rotas HTTP (OpenTelemetry).

### Modified Capabilities
<!-- Nenhum requisito de Identity/Catalog/Showcase muda; os enablers são transversais. -->

## Impact

- **Novo código**: `crates/api/src/openapi/**`, `crates/api/src/telemetry/**`.
- **Router raiz** (`crates/api/src/lib.rs`): middlewares de métricas/tracing e merge das rotas `/docs`, `/api-docs/openapi.json` e `/metrics`.
- **Boot** (`crates/api/src/main.rs`): inicialização do subscriber com camada OpenTelemetry (opcional por env).
- **Dependências**: `utoipa-swagger-ui` (compatível com `utoipa` 5), `opentelemetry`, `opentelemetry-otlp`, `opentelemetry_sdk`, `tracing-opentelemetry`; `tower-http` já presente com feature `trace`.
- **Testes/CI**: `crates/api/tests/observability_e2e.rs`; workflow de CI com artefato de trace.
- **Fora de escopo**: backend de visualização (Jaeger/Grafana), dashboards, alertas e mobile Dioxus.
