## 1. Setup, configuração e domínio

- [ ] 1.1 Adicionar dependências (`redis` async no `api`, `reqwest` com json, dev-dep `mock-protheus`) e verificar `cargo build -p api`
- [ ] 1.2 Criar `modules/gateway` (domain/application/infrastructure/interfaces) com modelos `Order`/`OrderItem`/`Customer`, páginas e portas (`ProtheusGatewayPort`, `GatewayCachePort`, `GatewayRateLimitPort`/`GatewayStore`); verificar testes unitários
- [ ] 1.3 Implementar `GatewaySettings` em `config.rs` (`MOCK_PROTHEUS_URL`, `REDIS_URL`, `GATEWAY_RATE_LIMIT_MAX`, `GATEWAY_RATE_LIMIT_WINDOW_SECONDS`, `GATEWAY_CACHE_TTL_SECONDS`) e `GatewayRuntime` no `AppState`, atualizando os construtores de testes/E2E; verificar `cargo build -p api`
- [ ] 1.4 Implementar `InMemoryGatewayStore` (cache com TTL e rate limit em janela fixa, chaves por usuário) e testes unitários; verificar `cargo test -p api --lib gateway`
- [ ] 1.5 Implementar `RedisGatewayStore` (GET/SETEX e INCR/EXPIRE) atrás das portas e seleção Redis/in-memory no boot; verificar build e comportamento de fallback

## 2. Aplicação, ACL e HTTP

- [ ] 2.1 Implementar use cases `GetProtheusOrdersUseCase`/`GetProtheusCustomersUseCase` com rate limit, cache key canônica, TTL e `Retry-After`; verificar testes unitários com fakes
- [ ] 2.2 Implementar `HttpProtheusAdapter` com ACL traduzindo pedidos/clientes do mock para os modelos internos e mapeando falhas para erro de upstream; verificar testes de mapeamento e `cargo test`
- [ ] 2.3 Estender `ApiError` com `TooManyRequests` (`Retry-After`), `BadGateway` (502) e `ServiceUnavailable` (503) mantendo `{ "errors": [...] }`; verificar testes unitários de `IntoResponse`
- [ ] 2.4 Expor `GET /api/gateway/protheus/pedidos` e `/clientes` com `AuthUser`, `X-Cache`, mapeamento de erros e anotações `utoipa`; merge no router raiz; verificar testes de router/handlers
- [ ] 2.5 Registrar handlers/DTOs do Gateway no agregador OpenAPI (`/docs` e `/api-docs/openapi.json` com `bearer_auth`); verificar testes do `openapi` e resposta `/docs`

## 3. Testes, infra e fechamento

- [ ] 3.1 Criar E2E `gateway_e2e.rs` sem Postgres/Redis externos (mock Protheus em porta efêmera, store in-memory, JWT via `JwtTokenIssuer`): 401 sem token, 200 com ACL, `X-Cache` MISS→HIT, 429 + `Retry-After`, isolamento por usuário, 502 upstream inválido, paths em `/docs` e contador em `/metrics`; verificar `cargo test -p api --test gateway_e2e`
- [ ] 3.2 Documentar variáveis do Gateway no `.env.example` e ajustar `docker-compose.yml`/`docker-compose.prod.yml` (envs `MOCK_PROTHEUS_URL`/`REDIS_URL` no serviço `api`); verificar config/compose
- [ ] 3.3 Atualizar `AGENTS.md` (raiz/`crates/api`), backlog (registro do EP-101 Gateway) e tasks OpenSpec; verificar docs
- [ ] 3.4 Rodar DoD completo: `fmt`, `clippy -D warnings`, `cargo test --workspace`, cobertura ≥95% (`cargo llvm-cov -p api --lib ... --fail-under-lines 95`), `bash scripts/check-memory-rs.sh` PASS, `cargo leptos build` e `openspec validate ep-101-gateway --strict`
