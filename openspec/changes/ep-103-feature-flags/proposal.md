## Why

O R1 já entregou Gateway (EP-101) e Bulk Process (EP-102), mas a ideia #19 — **Feature Flags** — ainda não existe. Ela é a vitrine de decisão dinâmica do Portfolio Hub: demonstrar modelagem de rollout percentual determinístico, allowlist de subjects, cache de leitura com invalidação, RBAC para mutações (admin) e observabilidade de avaliações — padrões de baixo acoplamento que o catálogo do MVP não exercita.

## What Changes

- Criar o módulo `crates/api/src/modules/flags` (domain/application/infrastructure/interfaces) como módulo de vitrine do R1 (não é BC do catálogo).
- Modelar o aggregate `FeatureFlag` com VOs (`FlagKey`, `FlagName`, `FlagDescription`, `FlagEnvironment`, `RolloutPercentage`, `TargetSubject`, `FlagStatus`) e regras de domínio:
  - chave única por `(environment, key)`; `key` imutável após criação;
  - `rollout_percentage` de 0 a 100; allowlist de `target_subjects` sem duplicatas e limitada;
  - ciclo de vida `Active → Archived` (arquivada não pode ser editada nem reativada);
  - registro de auditoria por mutação (`created`, `updated`, `archived`) com snapshot do estado.
- Expor endpoints protegidos por Bearer JWT (reutilizando `AuthUser`/`Role` do Identity):
  - `POST /api/flags` — cria flag (apenas `admin`; `member` recebe 403).
  - `GET /api/flags` — listagem paginada com filtros `environment`, `status` e `q` (key/nome).
  - `GET /api/flags/{id}` — detalhe.
  - `PUT /api/flags/{id}` — atualiza nome, descrição, toggle, rollout e allowlist (apenas `admin`).
  - `POST /api/flags/{id}/archive` — arquiva a flag (apenas `admin`).
  - `GET /api/flags/{id}/history` — histórico paginado de auditoria.
  - `GET /api/flags/evaluate/{environment}/{key}?subject=...` — avaliação determinística autenticada, retornando `{ key, environment, enabled, reason }` (`FlagNotFound`, `FlagArchived`, `FlagDisabled`, `TargetMatch`, `RolloutIncluded`, `RolloutExcluded`, `SubjectRequired`).
- Calcular o bucket de rollout com SHA-256 determinístico de `environment:key:subject` (primeiros 8 bytes mod 100 < `rollout_percentage`), sem aleatoriedade.
- Adicionar cache de definição de flag em memória com TTL (`FLAGS_CACHE_TTL_SECONDS`, default 30, 0 desativa) e header `X-Cache: HIT|MISS` na avaliação, com invalidação nas mutações do processo.
- Persistir flags e auditoria em schema próprio do módulo (`feature_flags`, `feature_flag_audit`) via migration `0008_feature_flags.sql`.
- Adicionar `Conflict` (409) ao `ApiError` para chave `(environment, key)` duplicada e flag arquivada, mantendo o envelope `{ "errors": [...] }`.
- Adicionar `FlagsSettings` ao `Settings`/`AppState` (`FlagsRuntime`) e variável `FLAGS_CACHE_TTL_SECONDS` no `.env.example`.
- Adicionar contadores Prometheus `feature_flag_evaluations_total{result}` e `feature_flags_changes_total{action}` em `/metrics`, spans de tracing por operação e documentação dos endpoints no agregador OpenAPI `/docs` (utoipa, `bearer_auth`).
- Adicionar superfície web admin em Leptos:
  - `/flags` — listagem paginada com filtros por ambiente/status e formulário de criação.
  - `/flags/{id}` — edição (toggle, rollout, allowlist), arquivamento, histórico e simulador de avaliação por `subject`.
  - Item "Feature Flags" no shell admin.
- Adicionar testes unitários (VOs, aggregate, política de avaliação, cache, use cases com fakes, métricas) e E2E (`flags_e2e.rs` com Postgres, JWT HS256): 401, 403 para member, criação/duplicidade 409, listagem/filtros, detalhe/update/archive, avaliação em todos os reasons, histórico, paths em `/docs` e métricas em `/metrics`.

## Capabilities

### New Capabilities
- `feature-flags`: gestão administrativa de feature flags com RBAC, rollout percentual determinístico, allowlist de subjects, avaliação com cache, auditoria e exposição em API/web/admin.

### Modified Capabilities
<!-- Nenhum requisito de Identity/Catalog/Showcase/Gateway/Bulk/OpenAPI/Observability muda; o módulo apenas reutiliza auth/RBAC, docs e telemetria. -->

## Impact

- **Novo código**: `crates/api/src/modules/flags/**`.
- **Banco**: migration `migrations/0008_feature_flags.sql` (`feature_flags`, `feature_flag_audit`; ownership do módulo, sem FK cross-BC).
- **Config/AppState**: `FlagsSettings` em `crates/api/src/config.rs` e `AppState` (atualização dos construtores de teste/E2E); `.env.example` com `FLAGS_CACHE_TTL_SECONDS`.
- **Erros HTTP**: nova variante `ApiError::Conflict` (409) no envelope `{ "errors": [...] }`.
- **Router/OpenAPI/telemetria**: merge das rotas, registro no `openapi` e novos contadores no registry de métricas.
- **Web**: `crates/web-leptos/src/features/flags/**`, rotas em `app.rs` e item no `shell_navigation`.
- **Testes**: unitários no módulo + `crates/api/tests/flags_e2e.rs` (Postgres real, sem Redis/Protheus).
- **Docs**: `AGENTS.md` (raiz/`crates/api`/`crates/web-leptos`), `backlog.md` (registro do EP-103 concluído) e `seed/ideas.json` (status da ideia #19 ao concluir).
- **Fora de escopo**: variantes/multivariate (A/B), segmentação por atributos customizados, agendamento de rollout, SDKs cliente, propagação em tempo real (WebSocket/SSE), multi-tenant e integração real com Protheus.
