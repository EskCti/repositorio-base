## Context

Ver `proposal.md` — Why. O monólito modular já tem Identity (`AuthUser`, `Role`/`RbacPolicy`, JWT HS256 `sub/role/exp`), agregador OpenAPI `/docs`, telemetria global (`/metrics` com registry manual + `TraceLayer`/OTel), migrations embutidas (`sqlx::migrate!` no boot), padrão de módulo por BC (`domain/application/infrastructure/interfaces/http`) usado por Identity/Catalog/Showcase/Gateway/Bulk, `ApiError` com envelope `{ "errors": [...] }` (401/403/404/413/429/502/503) e runtime no `AppState` (`GatewayRuntime`, `BulkRuntime`). Ainda não há `Conflict` (409), cache de leitura fora do Gateway nem feature flags. O Postgres é o estado externo compartilhado; Redis existe para o Gateway e não é requerido aqui (DEC-001/DEC-017 — sem broker no R1).

## Goals / Non-Goals

**Goals:**
- Módulo `flags` em `crates/api/src/modules/flags` com domínio puro (sem Axum/sqlx) e testes ≥95% em domain+application.
- Avaliação determinística e barata (hash SHA-256 + cache de definição com TTL e invalidação em mutações).
- RBAC nas mutações (admin-only) reaproveitando `Role` do Identity sem alterar o BC Identity.
- Auditoria de toda mutação com snapshot e histórico paginado.
- Superfície web Leptos completa (`/flags`, `/flags/{id}`) pelo padrão de server fns do Bulk.
- E2E determinístico com Postgres real e sem Redis/Protheus.

**Non-Goals:**
- Variantes/multivariate (A/B), segmentação por atributos customizados (geo, dispositivo, plano) ou regras compostas.
- Agendamento de rollout, aprovação em quatro olhos, SDKs cliente ou propagação em tempo real (WebSocket/SSE).
- Cache distribuído/invalidação pub/sub entre instâncias (o TTL cobre a convergência).
- Multi-tenant e integração real com Protheus.

## Decisions

- **Módulo dentro de `crates/api` (`modules/flags`)**: reutiliza `AuthUser`, `Role`, `ApiError`, `AppState`, `openapi` e `telemetry`; um crate isolado duplicaria JWT/telemetria e exigiria novo processo no compose. Alternativa descartada: crate `flags` separado.
- **Camadas**:
  - `domain`: VOs (`FlagId`, `FlagKey`, `FlagName`, `FlagDescription`, `FlagEnvironment`, `RolloutPercentage`, `TargetSubject`, `TargetSubjects`, `FlagStatus`), aggregate `FeatureFlag`, enum/política de avaliação (`Evaluation`, `EvaluationReason`, `evaluate`, `rollout_bucket`), entradas de auditoria (`FlagAuditEntry`, `FlagAction`) e portas (`FeatureFlagRepository`, `FlagAuditRepository`, `FlagCachePort`). Política local `FlagsPolicy::can_manage(role: Role) -> bool` (admin apenas) para não alterar `identity::domain::RbacPolicy`.
  - `application`: use cases `CreateFlagUseCase`, `UpdateFlagUseCase`, `ArchiveFlagUseCase`, `GetFlagUseCase`, `ListFlagsUseCase`, `ListFlagHistoryUseCase`, `EvaluateFlagUseCase`; DTOs de entrada/saída, filtros e paginação; helpers de classificação de erro (`is_flag_not_found`, `is_flag_conflict`, `is_forbidden`, `is_database_error`).
  - `infrastructure`: `SqlxFeatureFlagRepository`, `SqlxFlagAuditRepository`, `InMemoryFlagCache`.
  - `interfaces/http`: handlers, rotas e anotações `utoipa`.
- **VOs e invariantes** (validação acumulativa — RN-008/RN-009):
  - `FlagKey`: `trim()`, 1..=64, padrão `[a-z0-9._-]` (sem auto-lowercase; maiúsculas são erro). Imutável após criação.
  - `FlagName`: `trim()`, 2..=120. `FlagDescription`: opcional; `trim()`; ≤500 (vazio vira `None`).
  - `FlagEnvironment`: `Development | Staging | Production`, parse case-insensitive e serialização lowercase (`development|staging|production`). Imutável após criação.
  - `RolloutPercentage`: 0..=100; DTO recebe inteiro (`i64`) para validar valores fora do range na lista de erros em vez de falhar no serde.
  - `TargetSubject`: `trim()`, 1..=100; `TargetSubjects`: ≤500 itens, dedupe case-insensitive (chave `trim().to_lowercase()`), preservando o texto original `trim()`.
  - `FlagStatus`: `Active | Archived` (`active|archived`).
  - `FeatureFlag` carrega `id`, `key`, `environment`, `name`, `description: Option<FlagDescription>`, `enabled`, `rollout_percentage`, `target_subjects`, `status`, `created_by`, `updated_by`, `created_at`, `updated_at`. Timestamps `DateTime<Utc>` chegam aos métodos `create/update/archive` pelo use case (`Utc::now()`), mantendo o domínio determinístico nos testes.
  - `update(...)`: falha com `flag is archived` se `Archived`; revalida VOs acumulando erros; atualiza `updated_by/updated_at`. `archive(...)`: idem (arquivar já arquivada → conflito `flag is archived`).
- **Avaliação determinística**:
  - `EvaluationReason` (`FlagNotFound`, `FlagArchived`, `FlagDisabled`, `TargetMatch`, `RolloutIncluded`, `RolloutExcluded`, `SubjectRequired`) com `as_str()` para o DTO.
  - Ordem: status `Archived` → `false/FlagArchived`; `!enabled` → `false/FlagDisabled`; subject (trim, case-insensitive) na allowlist → `true/TargetMatch`; sem subject → `rollout == 100` → `true/RolloutIncluded`; `rollout == 0` → `false/RolloutExcluded`; caso contrário `false/SubjectRequired`; com subject → `bucket = u64::from_be_bytes(sha256("{environment}:{key}:{subject}")[0..8]) % 100`; `bucket < rollout` → `true/RolloutIncluded`, senão `false/RolloutExcluded`.
  - `sha2` já é dependência do `crates/api` (EP-102). `subject` na query: `trim()`; vazio → `None`; >100 caracteres → 400.
  - Flag inexistente não é erro HTTP: resposta 200 com `enabled = false` e `reason = "FlagNotFound"` (fail-closed).
- **Cache de definição**:
  - `FlagCachePort` assíncrono (`get`/`set`/`invalidate`) chaveado por `"{environment}:{key}"`; `InMemoryFlagCache` com `Mutex<HashMap<String, Entry { flag, expires_at }>>` e `Instant`.
  - `FlagsSettings { cache_ttl_seconds: u64 }` (`FLAGS_CACHE_TTL_SECONDS`, default 30; `0` desativa: `get` sempre `None`, `set` no-op). Apenas flags encontradas são cacheadas (sem negative cache).
  - `EvaluateFlagUseCase` retorna `EvaluationOutcome { evaluation, cache_hit }`; `cache_hit = true` somente quando veio do cache e a flag existia; header `X-Cache: HIT|MISS`.
  - `Create/Update/Archive` chamam `cache.invalidate("{environment}:{key}")` após persistir. Erros de cache são logados e tratados como miss (nunca bloqueiam a avaliação; `InMemoryFlagCache` é infalível na prática, mas a porta permanece `DomainResult` para futura implementação Redis).
- **Persistência (migration `0008_feature_flags.sql`, schema próprio do módulo)**:
  - `feature_flags` (`id uuid pk`, `flag_key text not null`, `environment text check in ('development','staging','production')`, `name text not null`, `description text`, `enabled boolean not null default true`, `rollout_percentage smallint not null default 0 check between 0 and 100`, `target_subjects jsonb not null default '[]'`, `status text not null default 'active' check in ('active','archived')`, `created_by uuid not null`, `updated_by uuid not null`, `created_at/updated_at timestamptz not null`, unique `(environment, flag_key)`).
  - Índices: `(environment, status)` e `(updated_at desc)`.
  - `feature_flag_audit` (`id bigserial pk`, `flag_id uuid not null references feature_flags on delete cascade`, `action text check in ('created','updated','archived')`, `actor_id uuid not null`, `changed_at timestamptz not null`, `snapshot jsonb not null`); índice `(flag_id, changed_at desc, id desc)`. Sem FK cross-BC (actor/created_by/updated_by são apenas UUID).
  - `target_subjects` mapeado via `sqlx::types::Json<Vec<String>>`; snapshot da auditoria via `serde_json::Value` (estado completo da flag após a mutação).
  - Violação de unicidade (SQLSTATE `23505`) no insert → `DomainErrors::single("flag key already exists")`; demais erros de banco → `"database error"` para virar 500.
  - Listagem: `WHERE` dinâmico com filtros opcionais; `q` busca `flag_key`/`name` com `ILIKE`, escapando `%`, `_` e `\`; ordenação `updated_at DESC, id ASC`; `total` via `COUNT(*)` com os mesmos filtros.
  - Listagem pode expor `target_subjects` no detalhe/listagem (DTO único `FeatureFlagOutDTO`).
- **API e erros**:
  - `ApiError` ganha `Conflict(Vec<String>)` (409) mantendo `{ "errors": [...] }`.
  - Rotas: `POST /api/flags` (201) e `GET /api/flags` (200); `GET /api/flags/{id}`, `PUT /api/flags/{id}`, `GET /api/flags/{id}/history`; `POST /api/flags/{id}/archive`; `GET /api/flags/evaluate/{environment}/{key}?subject=...`. Todas com `AuthUser`.
  - Escritas (`POST /api/flags`, `PUT /api/flags/{id}`, `POST /api/flags/{id}/archive`) validam `FlagsPolicy::can_manage(auth.claims.role)` → erro `forbidden` → 403. `member` que tenta escrever recebe 403 antes do repositório.
  - `PUT` é parcial: campos omitidos preservam o valor atual; `key`/`environment`, se enviados e diferentes dos atuais → 400 (`key is immutable`/`environment is immutable`).
  - Mapeamento: `flag not found` → 404; `flag key already exists`/`flag is archived` → 409; `forbidden` → 403; `database error` → 500; demais erros de domínio/validação → 400 com lista completa. Rejeições de JSON/path/query seguem o padrão do Bulk (400 no envelope).
  - `FlagAuditOutDTO { id, action, actor_id, changed_at, snapshot }`; `ListFlagsParams { page?, per_page?, environment?, status?, q? }`; paginação default `page=1`, `per_page=20` (1..=100), inválidos → 400. `environment`/`status` inválidos → 400.
  - DTOs utoipa: `CreateFlagInDTO`, `UpdateFlagInDTO`, `FeatureFlagOutDTO`, `FeatureFlagPageOutDTO`, `FlagAuditOutDTO`, `FlagAuditPageOutDTO`, `EvaluateFlagOutDTO`, `ListFlagsParams`, `ListFlagHistoryParams`.
- **Métricas e tracing**: estender `telemetry::metrics` com mapas `flag_evaluations` e `flag_changes` e funções `record_flag_evaluation(result: &str)` / `record_flag_change(action: &str)`; renderizar `feature_flag_evaluations_total{result="enabled|disabled"}` e `feature_flags_changes_total{action="created|updated|archived"}` junto ao bloco Bulk. `EvaluateFlagUseCase` emite `tracing::info_span!("flag_evaluate", key, environment, subject)` e os use cases de escrita emitem `flag_change` com `key`, `environment`, `action`; eventos de erro de cache/database. Rotas herdam o middleware HTTP global.
- **OpenAPI**: registrar handlers/DTOs em `crates/api/src/openapi` (paths, schemas e `security(("bearer_auth" = []))` nos handlers protegidos), no mesmo padrão do Bulk.
- **Config/AppState**: `FlagsSettings { cache_ttl_seconds: u64 }` em `config.rs` (`FLAGS_CACHE_TTL_SECONDS`, default 30, aceita 0) e `FlagsRuntime { settings, cache }` no `AppState` com `FlagsRuntime::from_pool(settings, pool)`, `FlagsRuntime::new(settings)` e `Default` (TTL default); atualizar construtores de teste/E2E e `.env.example`.
- **Web (Leptos)**: nova feature `features/flags` com `domain` (`FeatureFlag`, `FlagEnvironment`, `FlagStatus`, `FeatureFlagPage`, `FlagAuditEntry`, `FlagAuditPage`, `FlagEvaluation`, `CreateFlagForm`, `UpdateFlagForm`, `ListFlagsFilter`), `application` (`IFlagsApi` + use cases `ListFlagsUseCase`, `GetFlagUseCase`, `CreateFlagUseCase`, `UpdateFlagUseCase`, `ArchiveFlagUseCase`, `ListFlagHistoryUseCase`, `EvaluateFlagUseCase`), `infrastructure` (`HttpFlagsApi` com `#[server]` chamando a API via `reqwest` server-side com `bearer_auth(token)` e envelope `ApiResponse<T>`, propagando `{ "errors": [...] }` para `DomainErrors`), `presentation` (páginas `/flags` e `/flags/{id}`). Rotas em `app.rs` e item "Feature Flags" em `shell_navigation`. A UI de escrita fica visível a qualquer sessão e a API decide (403 exibido como lista completa de erros); o simulador de avaliação mostra `enabled` e `reason` e o botão "Avaliar" chama `evaluate`.
- **Testes**:
  - Unitários: VOs (limites/padrões/dedupe), aggregate (create/update/archive/conflito/timestamps), avaliação (todos os reasons, determinismo, vetores de bucket fixos, rollout 0/100, allowlist case-insensitive), cache (TTL, invalidação, TTL 0), policy RBAC, use cases com repositórios/cache fake (validação acumulada, 404/409/403, invalidação, métricas), render das métricas.
  - E2E `crates/api/tests/flags_e2e.rs` (requer `DATABASE_URL`, senão skip como `bulk_e2e.rs`): migra, cria admin/member e emite JWT HS256 via `JwtTokenIssuer`, monta `AppState` com `FlagsRuntime`; cobre 401, 403 member em create/update/archive, create 201 admin, duplicidade 409, validação acumulada 400, listagem/filtros/busca/paginação, detalhe/update parcial/update de chave 400, archive e conflito 409, histórico paginado, avaliação (not found, archived, disabled, target match, rollout, subject required, 100 sem subject), `X-Cache` MISS/HIT e invalidação após update (TTL > 0) e avaliações com TTL 0 sempre MISS, paths em `/docs`, contadores em `/metrics`.
  - Web: testes unitários de modelos/use cases e `cargo leptos build` (SSR+hydrate) no fechamento.
  - CI: atualizar `--ignore-filename-regex` do gate de cobertura para incluir `flags/(infrastructure|interfaces)`.

## Risks / Trade-offs

- **Cache em memória por instância** → mutações invalidam apenas o processo local; outras instâncias convergem em até `FLAGS_CACHE_TTL_SECONDS`. Evolução: cache Redis com invalidação pub/sub (fora de escopo).
- **Sem optimistic locking** → updates/archives concorrentes são last-write-wins; o cenário sequencial (arquivar duas vezes → 409) é garantido pela checagem de status após leitura. A auditoria preserva o snapshot de cada mutação.
- **Flag inexistente retorna 200 `FlagNotFound`** → evita quebra de clientes (fail-closed), ao custo de erros de digitação silenciosos; o campo `reason` explicita o motivo.
- **Rollout intermediário sem `subject` retorna `SubjectRequired` (false)** → nunca libera por engano quando o alvo não é identificável.
- **Listagem retorna `target_subjects`** → allowlists são limitadas a 500 itens e o painel é interno/autenticado; se crescer, separar DTO de resumo.
- **Bucket SHA-256** → determinístico e uniforme sem dependência nova; o teste usa vetores fixos para não depender de implementação externa. Mudar o algoritmo depois altera a distribuição dos subjects já avaliados (documentar como decisão estável).
- **E2E com cache** → testes gerais usam `cache_ttl_seconds = 0` para evitar HITs inesperados; um teste dedicado usa TTL > 0 e runtime novo para validar HIT/MISS/invalidação.
- **JSONB para allowlist** → suficiente para ≤500 itens e leitura sempre pela flag inteira; não há consulta indexada por subject (não necessária no R1).
