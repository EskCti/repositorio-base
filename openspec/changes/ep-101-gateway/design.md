## Context

Ver `proposal.md` — Why. O monólito modular já possui Identity (JWT/RBAC + `AuthUser`), `AppState { db, auth }`, agregador OpenAPI em `/docs`, telemetria global (métricas por `MatchedPath` + traces) e o crate isolado `mock-protheus` (`/mock/protheus/pedidos` e `/mock/protheus/clientes`) consumível por HTTP. O `docker-compose` já sobe Redis, `mock-protheus` (profile dev) e define `REDIS_URL`; `JWT_SECRET` é obrigatório e os claims são `sub/role/exp` (DEC-010). A decisão de arquitetura do R1 prevê o Gateway consumindo o mock Protheus via ACL (notas operacionais §4).

## Goals / Non-Goals

**Goals:**
- Entregar um módulo de vitrine `gateway` no `crates/api`, reutilizando auth/docs/telemetria existentes.
- Isolar o contrato externo do Protheus com ACL explícita e modelos internos estáveis.
- Aplicar JWT (401), rate limit por usuário (429 + `Retry-After`) e cache de GET 200 (`X-Cache`) com backed por Redis ou in-memory.
- Permitir E2E determinístico sem depender de Redis/Protheus externos (stores in-memory + mock HTTP local).

**Non-Goals:**
- Proxy genérico de todas as rotas de Identity/Catalog/Showcase.
- Integração real com Protheus, credenciais ou TLS mútuo.
- UI web/mobile para o Gateway, dashboards de rate limit ou eventos/broker.
- Cache distribuído com invalidação por evento; apenas TTL simples.

## Decisions

- **Módulo dentro de `crates/api` (`modules/gateway`)** em vez de novo crate/serviço: reutiliza `AuthUser`, `ApiError`, `AppState`, `openapi` e `telemetry` sem duplicar validação JWT; o `mock-protheus` continua crate isolado consumido por HTTP via ACL. Alternativa descartada: crate `gateway` separado (duplicaria configuração JWT/telemetria e exigiria novo serviço no compose).
- **Camadas**: `domain` (`Order`, `OrderItem`, `Customer`, `OrdersPage`, `CustomersPage`, portas `ProtheusGatewayPort`, `GatewayCachePort`, `GatewayRateLimitPort`), `application` (use cases `GetProtheusOrdersUseCase`/`GetProtheusCustomersUseCase` + política de chaves/janela e mapeamento de erros), `infrastructure` (`HttpProtheusAdapter` com `reqwest` + ACL; `RedisGatewayStore` com `redis` async; `InMemoryGatewayStore`), `interfaces/http` (handlers/routes + utoipa). Domínio sem Axum/reqwest/redis.
- **ACL de contrato**: `HttpProtheusAdapter` chama `GET {MOCK_PROTHEUS_URL}/mock/protheus/{pedidos,clientes}` e traduz o JSON externo para `OrdersPage`/`CustomersPage` internos:
  - pedido: `numero→number`, `filial→branch`, `cliente→customer_code`, `loja→store`, `data_emissao→issue_date`, `valor_total→total_value`, `status→status`, `itens→items` (`produto→product_code`, `descricao→description`, `quantidade→quantity`, `preco_unitario→unit_price`).
  - cliente: `codigo→code`, `loja→store`, `nome→name`, `cnpj→tax_id`, `cidade→city`, `uf→state`, `status→status`.
  - Erros de rede/status/parse viram erro de domínio `upstream unavailable`/`bad gateway`, mapeado para HTTP 502 `{ "errors": [...] }` sem vazar corpo/URL sensível.
- **Config e injeção**: `GatewaySettings { mock_protheus_url, rate_limit_max, rate_limit_window_seconds, cache_ttl_seconds }` em `config.rs` (`MOCK_PROTHEUS_URL` default `http://localhost:4001`, `GATEWAY_RATE_LIMIT_MAX` default 60, `GATEWAY_RATE_LIMIT_WINDOW_SECONDS` default 60, `GATEWAY_CACHE_TTL_SECONDS` default 30). `AppState` ganha `gateway: GatewayRuntime` com `settings` + `store: Arc<dyn GatewayStore>` (trait que agrega cache e rate limit). Em produção `main.rs` cria `RedisGatewayStore` quando `REDIS_URL` existe e `InMemoryGatewayStore` compartilhado quando ausente; testes/E2E injetam in-memory com settings sobrescritos. Alternativa descartada: ler env a cada request ou recriar store in-memory por handler (perderia contadores/cache entre chamadas).
- **Rate limiting em janela fixa**: chave `gateway:rl:{sub}:{window_start}` (`window_start = unix_secs / window * window`); `increment` atômico (Redis `INCR` + `EXPIRE`/pipeline; in-memory mutex). Se contagem > `rate_limit_max` → 429 com `{ "errors": ["rate limit exceeded"] }` e `Retry-After = window - (unix_secs % window)`. Erro de infraestrutura do store de rate limit → 503 `{ "errors": ["rate limiter unavailable"] }` (fail-closed); cache degrada para miss em erro (fail-open de leitura).
- **Cache**: chave `gateway:cache:{route}:{query}` com query canônica (endpoints atuais sem query; helper canonicaliza pares ordenados); somente respostas 200 são serializadas como JSON e guardadas por `cache_ttl_seconds`; response inclui `X-Cache: HIT`/`MISS`; erros 4xx/5xx do upstream não são cacheados. Em Redis usa `GET`/`SETEX`; in-memory usa map com expiração por `Instant`.
- **`ApiError` compartilhado**: estender `crates/api/src/modules/identity/interfaces/http/error.rs` com `TooManyRequests { errors, retry_after }` (header `Retry-After`), `BadGateway(Vec<String>)` (502) e `ServiceUnavailable(Vec<String>)` (503), mantendo `{ "errors": [...] }` (RN-008).
- **OpenAPI/telemetria**: handlers anotados com `#[utoipa::path]` (security `bearer_auth`) e registrados em `ApiDoc`; router do gateway mergeado no router raiz, herdando os middlewares globais de métricas/traces. `/docs` e `/metrics` públicos.
- **Testes**: unitários de ACL (mapas de campos), chaves/janela, store in-memory (TTL/cache e contador/Retry-After) e use cases com fakes; E2E `gateway_e2e.rs` sem Postgres/Redis externos — sobe `mock_protheus::router()` em porta efêmera, injeta `InMemoryGatewayStore`, emite JWTs HS256 via `JwtTokenIssuer`, cobre 401, 200/ACL, `X-Cache` HIT, 429 por usuário, isolamento entre usuários, 502 com upstream inválido, paths no OpenAPI e contador em `/metrics`.
- **Compose/env**: documentar vars no `.env.example`; garantir que `docker-compose.yml`/`docker-compose.prod.yml` passem `MOCK_PROTHEUS_URL` e `REDIS_URL` ao serviços `api`/`gateway` conforme necessário (sem segredos).

## Risks / Trade-offs

- **Rate limit em janela fixa permite rajadas na virada da janela** → aceitável para vitrine/R1; interface de porta permite trocar por sliding window/token bucket depois.
- **Redis indisponível** → cache degrada para miss; rate limiter retorna 503 (fail-closed) em vez de liberar tráfego sem limite.
- **Contrato do mock Protheus mudar** → ACL centraliza o mapeamento e testes de campos falham cedo; nenhum campo externo vaza direto para o DTO interno.
- **Acoplamento de auth Gateway↔Identity** → reutiliza `AuthUser` e segredo HS256 já existentes (Conformist/OHS); sem duplicar JWT.
- **Custo de abrir conexão Redis por request** → `GatewayRuntime` compartilha store/adapter no `AppState` (Arc); Redis client multiplexado reaproveita conexão.
- **E2E com mock local efêmero** → usar `tokio::net::TcpListener` em `127.0.0.1:0` e aguardar bind antes de chamar; sem portas fixas no CI.
