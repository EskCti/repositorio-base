## Why

O MVP do Portfolio Hub terminou com os BCs e enablers, mas o primeiro módulo de vitrine do R1 — o **API Gateway** (ideia #1: JWT/rate limit/cache) — ainda não existe. Ele demonstra padrões de borda (autenticação, proteção contra abuso, cache e ACL para o Protheus mock) e prepara o consumo do mock Protheus já criado no EP-000 sem acoplar o domínio ao contrato externo.

## What Changes

- Criar o módulo `crates/api/src/modules/gateway` (domain/application/infrastructure/interfaces), como enabler/módulo de vitrine do R1 (não é BC de domínio do catálogo).
- Expor endpoints protegidos por Bearer JWT (reutilizando o `AuthUser` do Identity):
  - `GET /api/gateway/protheus/pedidos`
  - `GET /api/gateway/protheus/clientes`
- Implementar **ACL** explícita: adapter HTTP consulta o `mock-protheus` (`MOCK_PROTHEUS_URL`) e traduz o payload externo para modelos internos estáveis (`Order`/`OrderItem`/`Customer`), isolando o contrato Protheus.
- Implementar **rate limiting** por usuário (`sub` do JWT) em janela fixa, configurável por env, retornando `429` com `{ "errors": [...] }` e `Retry-After` ao exceder o limite.
- Implementar **cache** de respostas GET bem-sucedidas por rota/query com TTL configurável (`X-Cache: HIT|MISS`), usando Redis quando `REDIS_URL` estiver definido e fallback in-memory quando ausente (dev/testes).
- Adicionar `GatewayConfig` ao `AppState`/`Settings` com `MOCK_PROTHEUS_URL`, `REDIS_URL`, `GATEWAY_RATE_LIMIT_MAX`, `GATEWAY_RATE_LIMIT_WINDOW_SECONDS`, `GATEWAY_CACHE_TTL_SECONDS`.
- Documentar os endpoints no agregador OpenAPI `/docs` (utoipa); métricas/tracing reutilizam `telemetry` (middleware global).
- Adicionar testes unitários (ACL, cache key, rate limit/store in-memory) e E2E (401 sem token, 200 com token, cache HIT, 429, 502 quando upstream falha, paths em `/docs`).

## Capabilities

### New Capabilities
- `gateway`: API Gateway autenticado para o Protheus mock, com ACL, rate limiting por usuário e cache de respostas.

### Modified Capabilities
<!-- Nenhum requisito de Identity/Catalog/Showcase/OpenAPI/Observability muda; o gateway apenas reutiliza auth, docs e telemetria. -->

## Impact

- **Novo código**: `crates/api/src/modules/gateway/**`.
- **Config/AppState**: `GatewayConfig` em `crates/api/src/config.rs` e `AppState` (atualização dos construtores de teste/E2E); `.env.example` com variáveis do gateway.
- **Router/OpenAPI**: merge das rotas do gateway e registro dos handlers/DTOs em `crates/api/src/openapi`.
- **Dependências**: `redis` (cliente assíncrono para cache/rate limit) e `reqwest` no `crates/api` (ACL HTTP); `mock-protheus` permanece crate isolado consumido via rede.
- **Testes**: unitários no módulo + `crates/api/tests/gateway_e2e.rs` (mock upstream local e stores in-memory; não exige Redis externo no CI).
- **Fora de escopo**: integração real com Protheus/credenciais, composição de rotas de Identity/Catalog via gateway, dashboard web/mobile, broker de eventos e rate limit distribuído multi-região.
