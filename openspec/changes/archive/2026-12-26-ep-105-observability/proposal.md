## Why

O EP-004 entregou a base de observabilidade do MVP (contadores Prometheus por rota em `/metrics`, `TraceLayer` e exportação OTLP opcional), mas a ideia #18 do R1 — **Observabilidade OpenTelemetry** — ainda está incompleta como vitrine. Hoje o trace não atravessa a fronteira HTTP (API → Protheus mock), os logs não carregam `trace_id`/`span_id` para correlação, a latência não tem histograma/percentis, não há medição de requisições em andamento nem uma visão operacional no web admin. Sem isso, a operação não consegue diagnosticar latência/erros de ponta a ponta nem demonstrar correlação traces × métricas × logs.

## What Changes

- **Propagação W3C Trace Context (ingress/egress)**:
  - middleware global lê `traceparent` da requisição (validação de versão `00`, `trace-id` de 32 hex não nulo, `parent-id` de 16 hex não nulo e flags) e gera IDs W3C válidos quando ausente/inválido;
  - toda resposta HTTP passa a expor `X-Trace-Id` com o `trace-id` da requisição;
  - spans de requisição passam a usar a rota template (baixa cardinalidade) e a carregar `trace_id`/`span_id`;
  - o ACL HTTP do Gateway (`HttpProtheusAdapter`) propaga `traceparent` ao `mock-protheus` com o contexto corrente do span, permitindo trace ponta a ponta entre API e ERP mock.
- **Logs estruturados correlacionados**:
  - `LOG_FORMAT=text|json` (default `text`) escolhe o formato do subscriber local; JSON emite campos estruturados;
  - eventos de log dentro de uma requisição/spans de negócio passam a incluir `trace_id` e `span_id` coerentes com o `traceparent` recebido/gerado.
- **Métricas Prometheus avançadas**:
  - **BREAKING** `http_request_duration_seconds` passa de `summary` para `histogram` com buckets configuráveis por `METRICS_LATENCY_BUCKETS` (default `0.005,0.01,0.025,0.05,0.1,0.25,0.5,1,2.5,5,10`), mantendo `_sum`/`_count` e adicionando `_bucket{le=...}` para cálculo de percentis;
  - novo gauge `http_requests_in_flight{method,route}` (incrementa ao iniciar e decrementa ao finalizar, inclusive em erro/404);
  - novos gauges de processo `process_start_time_seconds` e `app_info{service,version}` em `/metrics`.
- **Spans de negócio padronizados nos módulos R1**:
  - padronizar atributos e marcação de erro nos spans `bulk_job`, `flag_evaluate`, `flag_change` e `pdf_generate` já existentes;
  - adicionar span `gateway_protheus` com `resource` (`pedidos`/`clientes`), `cache` (`HIT`/`MISS`) e `upstream_status`, e evento/atributo de erro em falhas;
  - erros de spans (upstream/validação/banco) MUST ser registrados com status de erro coerente com a resposta HTTP.
- **Configuração de observabilidade**:
  - novo `ObservabilitySettings` em `config.rs` (`LOG_FORMAT`, `METRICS_LATENCY_BUCKETS`, `OTEL_SAMPLE_RATIO` default `1.0` e `OTEL_EXPORTER_OTLP_ENDPOINT`/`OTEL_SERVICE_NAME` opcionais), com validação estrita (formato, buckets positivos crescentes, ratio em `0..=1`);
  - exportação OTLP de traces continua opcional/no-op sem endpoint, agora com sampler `ParentBased(TraceIdRatioBased)` e recurso com `service.name`/`service.version`;
  - `.env.example` documenta as novas variáveis.
- **Painel web admin de observabilidade**:
  - nova feature `features/observability` no `web-leptos` com parser puro da exposição Prometheus e use case de resumo;
  - rota protegida `/observability` com cards (status do `/health`, requisições totais, taxa de erro, latência média/p95, requisições em voo) e tabela por rota/status, com botão de atualizar e exibição completa dos erros da API (RN-008);
  - item "Observabilidade" no shell admin.
- **Testes e documentação**:
  - unitários de parser/formatter W3C, middleware de trace, injeção em log JSON, registry (histograma/in-flight/processo), config e spans de negócio;
  - E2E atualizado (`observability_e2e.rs`) cobrindo `traceparent` válido/inválido, `X-Trace-Id`, correlação em log JSON, novas métricas e `/docs`; `gateway_e2e.rs` validando `traceparent` propagado ao upstream;
  - testes unitários da feature web (parser/summary/use case com fake);
  - atualização de `AGENTS.md`, `backlog.md`, `.env.example` e specs consolidadas ao finalizar.

## Capabilities

### New Capabilities
<!-- Nenhuma capability nova: a evolução estende a capability `observability` criada no EP-004. -->

### Modified Capabilities
- `observability`: métricas Prometheus passam a incluir histograma de latência, gauge de requisições em voo e métricas de processo; adiciona propagação W3C Trace Context (ingress/egress), logs estruturados correlacionados, spans de negócio padronizados nos módulos R1, configuração validada de telemetria e painel web `/observability`.

## Impact

- **Backend**: `crates/api/src/telemetry/**` (trace context, middleware/span, logs, métricas, OTLP), `crates/api/src/config.rs` (`ObservabilitySettings`), `crates/api/src/main.rs` (boot da telemetria), `crates/api/src/lib.rs` (ordem de middlewares/layers), `crates/api/src/modules/gateway/infrastructure/http_protheus_adapter.rs` (propagação `traceparent`) e spans nos módulos `bulk`/`flags`/`pdf`.
- **Observabilidade HTTP**: todas as respostas ganham o header aditivo `X-Trace-Id`; `/metrics` mantém `http_requests_total` e passa a renderizar `http_request_duration_seconds` como histograma (`_bucket`/`_sum`/`_count`) mais os gauges `http_requests_in_flight`, `process_start_time_seconds` e `app_info`.
- **Banco**: nenhuma migration/tabela nova (telemetria é transversal e stateless).
- **Dependências**: sem novas crates externas previstas (reutiliza `rand`, feature `json` do `tracing-subscriber`, `opentelemetry_sdk` e `reqwest` já presentes); ajustes de features apenas se necessário para sampler/recurso OTel.
- **Config/env**: `LOG_FORMAT`, `METRICS_LATENCY_BUCKETS`, `OTEL_SAMPLE_RATIO` adicionadas ao `.env.example`; `OTEL_EXPORTER_OTLP_ENDPOINT`/`OTEL_SERVICE_NAME` seguem opcionais (no-op sem coletor).
- **Web**: `crates/web-leptos/src/features/observability/**`, rota `/observability` em `app.rs` e item em `shell_navigation`.
- **Testes/CI**: unitários em `telemetry` e `features/observability`; E2E `observability_e2e.rs` e `gateway_e2e.rs`; gate de cobertura de domain+application continua cobrindo o código puro de `telemetry` (≥95%).
- **Docs**: `AGENTS.md` (raiz/`crates/api`/`crates/web-leptos`), `docs/planning/portfolio-base/backlog.md` (registro do EP-105) e atualização das specs consolidadas no archive.
- **Fora de escopo**: backend externo de traces/métricas (Jaeger/Prometheus server/Grafana), dashboards persistidos/alertas/SLOs, exportação OTLP de métricas e logs (métricas via scrape Prometheus em `/metrics`; logs via stdout text/JSON), amostragem por rota, bagagem (`baggage`)/`tracestate` além do repasse opaco, SSE/WebSocket no painel e mobile Dioxus.
