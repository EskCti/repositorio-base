## Context

Ver `proposal.md` — Why. O repositório está pós-R1: monólito modular Rust (Axum 0.8 + sqlx 0.8/Postgres), Identity com Bearer JWT HS256 (`AuthUser`, papéis `admin`/`member`), agregador OpenAPI `/docs` + `/api-docs/openapi.json`, telemetria transversal (`/metrics`, spans, `X-Trace-Id`), migrations embutidas por `sqlx::migrate!`, padrão de módulo por BC (`domain/application/infrastructure/interfaces::http`), `AppState` com `db` + runtimes de módulos e web admin Leptos SSR com shell, `RequireAuth` e server fns HTTP (`ApiResponse` preservando `{ "errors": [...] }`). O EP-107 está aprovado no gate T10/T11 (`docs/discovery/ml-pricer/validation.md`): discovery/modelagem/backlog em `docs/discovery/ml-pricer/*`, `docs/modeling/portfolio-base/*` (DEC-021..DEC-031) e `docs/planning/portfolio-base/backlog.md` §EP-107 (US-050..US-055; 34 tasks). As hipóteses PEND-009..PEND-018 têm plano de confirmação no início desta change e qualquer divergência pós-gate entra por T08/T09.

Restrições: docs em pt-br; `domain`/`application` puros (sem Axum/sqlx/reqwest); erros via `shared_kernel::DomainResult`/`DomainErrors` com lista completa (RN-008/RN-014) e envelope `{ "errors": [...] }`; dinheiro em centavos `i64` e percentuais em bps `u32` com aritmética inteira (`i128` intermediário), sem `f64`; dados fiscais `NCM`/`EAN`/`CSOSN` sempre da fonte, nunca default; MVP somente leitura (sem escrita no Mercado Livre); mobile fora do escopo; nenhum join cross-BC.

## Goals / Non-Goals

**Goals:**
- Implementar o BC-04 `ml-pricing` em `crates/api/src/modules/ml_pricing` com domínio puro e cobertura ≥95% em `domain`+`application`.
- Entregar o contrato REST autenticado `/api/pricing/*` com validação acumulada, OpenAPI (tag `ml-pricing`), métricas/spans e migration própria.
- Entregar a superfície web admin em `crates/web-leptos` consumindo a API via HTTP, com estados vazios/erro e acessibilidade WCAG 2.2 AA.
- Validar o fluxo crítico por E2E real (Postgres + JWT) e manter o DoD do repositório verde.
- Executar o planejamento com rastreabilidade explícita para as skills (`.opencode/skills/<skill>/SKILL.md`) e agents (`.opencode/agent/*.md`) do repositório.

**Non-Goals:**
- Escrita/ajuste automático de anúncio, campanhas, publicação ou API real de escrita do Mercado Livre.
- Impostos no cálculo, múltiplos custos por faixa/quantidade, exportação CSV/PDF, vínculo/join ao Catalog, multi-tenant/owner, mobile Dioxus e integração Protheus.
- Alterar requisitos dos BCs existentes (Identity/Catalog/Showcase/Gateway/Bulk/Flags/PDF) ou introduzir broker/event bus.

## Decisions

### 1. Estrutura do BC e direção de dependências
- Novo módulo `crates/api/src/modules/ml_pricing` com `domain` (VOs, `Offer`, domain services, eventos, portas), `application` (DTOs, use cases, queries, fakes de teste), `infrastructure` (repositórios sqlx, parser CSV/ACL) e `interfaces::http` (handlers finos, rotas, `utoipa`).
- Dependências apontam para dentro: `interfaces -> infrastructure -> application -> domain`; `domain` e `application` não importam Axum/sqlx/reqwest. A composição fica nos handlers/`AppState`: cada handler monta os adapters a partir de `state.db` (`Arc<dyn Port>`), sem injetar repositórios por módulo no `AppState` (convenção de `crates/api/AGENTS.md`).
- `PricingRuntime { settings }` no `AppState` (padrão de `FlagsRuntime`/`PdfRuntime`) e `PricingSettings` em `crates/api/src/config.rs`: `PRICING_IMPORT_MAX_BYTES` (default 2 MiB) e `PRICING_IMPORT_MAX_ROWS` (default 10.000), ambos positivos (valor inválido impede o boot). Atualizar `Settings::from_env`, construtores de teste/E2E e `.env.example`.
- Alternativa descartada: crate separado ou microserviço — sem evidência de time/escala (DEC-001/DEC-021).

### 2. Modelo tático (DDD)
- **VOs** imutáveis com validação acumulada (`DomainErrors`, RN-008/RN-014):
  - `OfferId` (UUID), `OfferCode` (trim + maiúsculas; 1..=64; único no repositório), `ProductTitle` (trim; 2..=200).
  - `Money` (centavos `i64` BRL; operações inteiras), `BasisPoints` (`u32`; 0..=10.000), `SupplierCost` (≥0; zero sinaliza custo ausente), `MarketplaceFee { percent_bps: BasisPoints, fixed_cents: Money }`, `ShippingCost` (≥0), `SalePrice` (>0), `TargetMargin` (0..=10.000 bps).
  - `Ncm` (8 dígitos), `Ean` (8/12/13/14 dígitos), `Csosn` (3 dígitos), `TaxData { ncm?, ean?, csosn? }` — campo vazio/`None` permanece ausente, sem default (RN-015).
  - `OfferStatus` (`Active`/`Inactive`, default `Active`), `DivergenceKind` (`Loss`/`MarginBelowTarget`/`MissingCost`/`MissingTaxData`/`InvalidTaxData`) e `DivergenceSeverity` (`Low`/`Medium`/`High`/`Critical`).
- **Aggregate `Offer`** com `create`/`reconstitute` e atualizações de título/código/custo/tarifa/frete/preço/margem/fiscais e `activate`/`deactivate`; timestamps recebidos do use case (`Utc::now()`) para manter o domínio determinístico nos testes. Nenhuma referência a outro BC/aggregate. Cálculos não ficam na entidade.
- **Domain services puros** (sem I/O):
  - `MarginCalculator` (a política de precificação fica aqui; sem struct duplicada `PricingPolicy`): `fee_percent_cents = round_half_up(sale_price_cents * fee_percent_bps / 10000)`; `you_receive_cents = sale_price_cents - fee_percent_cents - fee_fixed_cents - shipping_cents`; `profit_cents = you_receive_cents - supplier_cost_cents`; `margin_bps = round_half_up(profit_cents * 10000 / sale_price_cents)`; `denominator_bps = 10000 - fee_percent_bps - target_margin_bps`; `denominator_bps <= 0` → `DomainErrors`; `suggested_price_cents = round_half_up((supplier_cost_cents + shipping_cents + fee_fixed_cents) * 10000 / denominator_bps)`. `round_half_up` inteiro com `i128` (meio para cima; negativo meio para longe do zero), sem `f64` (RN-010/RN-011/RN-012/RN-013).
  - `DivergencePolicy::evaluate(offer, calculation) -> Vec<Divergence>`: `profit < 0` → `Loss`/`Critical`; `margin < target` e `profit >= 0` → `MarginBelowTarget` (`High` se gap ≥ 500 bps, senão `Medium`); `supplier_cost == 0` → `MissingCost`/`Medium`; algum fiscal ausente → `MissingTaxData`/`Low`; inválido em diagnóstico → `InvalidTaxData`/`Low` (RN-016).
  - Cenários A–H de `docs/discovery/ml-pricer/{elicitation,domain-model}.md` são a matriz de aceite dos testes unitários.
- **Eventos internos** `OfferUpdated`/`OfferDivergenceDetected` como structs em `domain/events.rs`, sem publicação/bus (DEC-028).

### 3. Portas e adapters (Clean/Hexagonal)
- **Portas em `domain/ports.rs`** (traits assíncronos, tipos de domínio):
  - `OfferRepository`: `save`, `find_by_id`, `find_by_code`, `delete`.
  - `OfferReadRepository` (CQRS): `list(OfferFilter, PageQuery) -> Page<OfferSummary>`, `find_detail(OfferId) -> Option<OfferDetail>`, `list_divergences(DivergenceFilter, PageQuery) -> Page<DivergenceView>`.
  - `OfferImportPort`: `parse_csv(bytes) -> Vec<ImportRow>`, com `ImportRow { line, result: Result<OfferDraft, Vec<ImportRowError>> }` e `ImportRowError { line, field, message }`; o domínio não conhece biblioteca/HTTP/CSV concreto.
  - `MarketplaceCatalogPort` (leitura futura) apenas declarada, sem adapter nem uso no MVP (RN-019).
- **Adapters em `infrastructure`**:
  - `SqlxOfferRepository` (escrita) com mapeamento row↔`Offer` (centavos/bps, fiscais `NULL`); violação de unicidade `23505` no `code` → erro de domínio `offer code already exists` (→ 409); demais falhas de banco → `database error` (→ 500).
  - `SqlxOfferReadRepository` (leitura CQRS): SQL do próprio schema filtra `code`/título/status e ordena de forma estável; as linhas são mapeadas e enriquecidas com `MarginCalculator`/`DivergencePolicy` (regras no domínio, não duplicadas em SQL); filtros de severidade/kind e paginação são aplicados sobre o resultado calculado. Trade-off aceito para o MVP (≤10k ofertas, RNF-016) e passível de otimização posterior sem mover regra para SQL.
  - `CsvOfferImportSource` (ACL): cabeçalho canônico de 11 colunas (`code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn`); aceita `,` ou `;` conforme cabeçalho, UTF-8 com BOM opcional, linhas vazias ignoradas; converte moeda (`100.00`/`100,00`/`R$ 176,47`) e percentual (`12`/`12%`/`12,5`) para centavos/bps por parsing decimal de string (sem `f64`); acumula erros por linha/campo; limites vêm de `PricingSettings`.
- **Migration `migrations/0010_ml_pricing_offers.sql`**: tabela `ml_pricing_offers` (`id uuid pk`, `code text not null unique`, `title text not null`, `supplier_cost_cents bigint not null check >= 0`, `fee_percent_bps integer not null check between 0 and 10000`, `fee_fixed_cents bigint not null check >= 0`, `shipping_cost_cents bigint not null check >= 0`, `current_price_cents bigint not null check > 0`, `target_margin_bps integer not null check between 0 and 10000`, `ncm`/`ean`/`csosn` text nullable, `status text not null check in ('Active','Inactive')`, `created_at`/`updated_at` timestamptz not null); índices auxiliares por status/atualização; sem FK/join cross-BC e sem default fiscal (DEC-029).

### 4. Aplicação, contrato HTTP e erros
- **DTOs** em `application/dto.rs` com `serde` + `ToSchema`, campos em `snake_case` (convenção dos DTOs existentes; a menção camelCase na discovery era `[suposição]` e não muda o contrato) em centavos/bps: `OfferInDTO` (`code`, `title`, `supplier_cost_cents`, `fee_percent_bps`, `fee_fixed_cents`, `shipping_cost_cents`, `current_price_cents`, `target_margin_bps`, `tax_data{ncm?,ean?,csosn?}`, `status?`), `OfferOutDTO` (inclui `pricing{you_receive_cents, profit_cents, margin_bps, suggested_price_cents}`, `divergences[]`, `tax_data`, `status`, timestamps), `OfferSummaryDTO`, `PricingSimulationInDTO/OutDTO`, `OfferImportReportDTO`/`ImportRowErrorDTO`, `DivergenceOutDTO`/`DivergenceReportDTO`, params de listagem/filtros/paginação.
- **Use cases/queries**: `CreateOfferUseCase`, `UpdateOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase` (sem persistir), `ImportOffersUseCase` (parseia via porta, valida cada linha com VOs/`Offer`, upsert por `code` via `find_by_code`+`save`, monta relatório), `GetOfferQuery`, `ListOffersQuery`, `ListDivergencesQuery`. Paginação default `page=1`, `per_page=20` (1..=100); filtros/valores inválidos → erros acumulados → 400.
- **Rotas** em `interfaces/http` registradas em `crates/api/src/lib.rs`: `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, `POST /api/pricing/import`, `GET /api/pricing/divergences`. Todas com `AuthUser` (sem RBAC extra: `admin`/`member` operam; RN-018/DEC-027); nenhuma rota pública.
- **Erros**: `ApiError` já existente (`BadRequest`/`Unauthorized`/`NotFound`/`Conflict`/`PayloadTooLarge`/`Internal`) com envelope `{ "errors": [...] }`; `400` validação/filtro, `401` token ausente/inválido, `404` oferta desconhecida, `409` código duplicado, `413` arquivo acima de `PRICING_IMPORT_MAX_BYTES`; rejeições de JSON/path/query convertidas em 400 com lista no envelope. `POST /api/pricing/import` usa `Multipart` + `DefaultBodyLimit::max(max_bytes + 64 KiB)` (padrão do Bulk), campo `file`, `text/csv`.
- **OpenAPI/telemetria**: registrar handlers e DTOs no agregador `crates/api/src/openapi/mod.rs` com tag `ml-pricing` e `security(("bearer_auth" = []))`; adicionar contadores Prometheus `pricing_offers_changes_total{action=created|updated|deleted}`, `pricing_divergences_detected_total{kind}`, `pricing_import_rows_total{result=accepted|rejected}` em `telemetry::metrics`; spans `pricing_calculate` (simulação/cálculo) e `pricing_import` (linhas/status) com `telemetry::spans::record_error` em falha, herdando `traceparent` da requisição.

### 5. Web admin (Leptos SSR)
- Nova feature `crates/web-leptos/src/features/ml_pricing` (diretório Rust válido; a rota/UX continua `/pricing` e a capability `ml-pricing` — override registrado em relação à grafia `features/ml-pricing` da discovery), seguindo a cadeia `domain -> application -> infrastructure -> presentation`:
  - `domain`: modelos espelho `OfferSummary`, `OfferDetail`, `OfferForm`, `PricingCalculation`, `DivergenceItem`, `DivergenceReport`, `ImportReport`, enums de status/severidade/kind e helpers de formatação centavos→R$/bps→% e parse de R$/percentual para centavos/bps (sem regra de negócio).
  - `application`: porta `IPricingApi` e use cases UI `ListOffersUseCase`, `GetOfferUseCase`, `SaveOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase`, `ImportOffersUseCase`, `ListDivergencesUseCase`, preservando `DomainErrors` (RN-008).
  - `infrastructure`: `HttpPricingApi` com server fns (`#[server]`, reqwest server-side, Bearer do `localStorage`, envelope `ApiResponse`) para JSON e upload multipart CSV (usando o padrão do Bulk/`FileReader` no wasm), propagando a lista completa de erros.
  - `presentation`: páginas `/pricing`, `/pricing/offers/new`, `/pricing/offers/:id`, `/pricing/import`, `/pricing/divergences` sob `RequireAuth`; item "Precificador" em `shared/shell_navigation.rs`; rotas em `app.rs`; estados vazio/carregando/erro com retry; labels, foco visível e erros associados (WCAG 2.2 AA); campos fiscais opcionais sem default; erros completos exibidos.
- Alternativa descartada: chamada in-process ao domínio no web (DEC-015/PEND-007).

### 6. Testes, cobertura, CI e memória
- Unitários Rust: VOs/`Offer` (limites, normalização, acumulação, fiscais ausentes, cenário H), `MarginCalculator` (A/B/C/E/F e erro D), `DivergencePolicy` (E/F/G e limiar 500 bps), use cases/queries com fakes (conflito 409, 404, simulação sem persistir, importação/upsert/relatório, filtros/paginação), mapeamentos dos adapters, métricas/spans e `PricingSettings`.
- Web: testes unitários de modelos/use cases/formatação/erros e render tests das páginas/estados quando aplicável; `cargo leptos build` (SSR+hydrate/wasm).
- E2E `crates/api/tests/ml_pricing_e2e.rs` (Postgres real, JWT HS256, skip sem `DATABASE_URL` como `flags_e2e.rs`): 401; CRUD 201/200/204/400/404/409; validação acumulada (cenário H); simulate A/B/C/E/F e erro D; import 200 com relatório H, 400 cabeçalho/linhas, 413 bytes; divergences com filtros/paginação; fluxo crítico importar/criar → painel → detalhe/simulação → divergências; `/docs` com tag `ml-pricing`; `/metrics` com `pricing_*`.
- Gates: `cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95 --ignore-filename-regex '(...|ml_pricing)/(infrastructure|interfaces)'` (≥95% em `ml_pricing/{domain,application}`), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo leptos build`, `bash scripts/check-memory-rs.sh`, `bash scripts/check-mobile-boundaries.sh`, `GET /health` = 200 e `openspec validate ep-107-ml-pricer --strict`; ajustar CI apenas se o novo E2E/gate de cobertura não for descoberto automaticamente.

### 7. Uso de agents e skills do `.opencode` no planejamento/execução
- **Agents** (`.opencode/agent/*.md`): `ddd-implementer` é o executor de cada task de implementação (lê `AGENTS.md`, backlog/modelo, aplica a skill da camada, roda fmt/lint/test/coverage e commita só quando pedido); `quality-reviewer` audita o fechamento/DoD sem editar arquivos (rastreabilidade, fronteiras, erros acumulados, testes/cobertura, memória, segurança) e devolve veredito; `domain-architect`/`delivery-planner`/`analysis-specialist` foram usados no planejamento (discovery/modelagem/backlog) e só voltam se uma ressalva PEND exigir T08/T09.
- **Skills** (`.opencode/skills/<nome>/SKILL.md`) por camada/task: `config-new-module-rs` (scaffold do módulo), `core-value-object-rs`, `core-entity-rs`, `core-domain-service-rs`, `core-repository-rs`, `core-dto-rs`, `core-use-case-rs`, `core-query-cqrs-rs`, `backend-data-rs`, `config-sqlx-rs`, `backend-controller-rs`, `api-docs-rs`, `config-cicd-rs`, `frontend-entity-leptos`, `frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`, `frontend-form-leptos`, `config-shared-web-leptos`, `test-unit-rs`, `test-e2e-rs`, `validation-quality-gate` e `config-agents-md`; planejamento/rastreabilidade: `req-ddd-modeling` e `req-agile-planning`.
- Cada task do `tasks.md` cita **Skill** (caminho `.opencode/skills/<skill>/SKILL.md`), **Agent** (`.opencode/agent/ddd-implementer.md` para execução; `.opencode/agent/quality-reviewer.md` para os gates) e **Verificação** (comandos objetivos). Os nomes de agent da stack (`Core Value Object (Rust)` etc.) do backlog são mapeados para a skill correspondente + `ddd-implementer`; não há agent específico por camada em `.opencode/agent/`.

## Risks / Trade-offs

- **Fórmulas/tarifa/frete/arredondamento `[suposição]` (PEND-009/010/011/012/013/018) divergirem da prática do dono** → confirmar no início da execução; manter a fórmula provisória das specs se confirmada; qualquer mudança vira T08/T09 com atualização de specs/tasks/testes antes de codar.
- **Planilha real heterogênea** → ACL CSV estrita no cabeçalho canônico, suporte a `,`/`;` e vírgula/ponto decimal documentado, relatório por linha/campo e fixtures sintéticas (PEND-012/016/023).
- **Filtro/paginação de divergências calculados em memória** → aceitável para ≤10k ofertas no MVP; SQL filtra code/título/status e as regras ficam nos domain services; medir RNF-016 e otimizar depois sem duplicar regra em SQL.
- **Concorrência no `code` único** → constraint no banco + mapeamento de `23505` para 409; updates/exclusões são sequenciais no MVP.
- **Dados fiscais incompletos** → `NULL`/ausente, `MissingTaxData` e nenhum valor derivado; formato inválido rejeitado com lista completa (RN-015).
- **Upload multipart no web/wasm** → reutilizar o padrão do Bulk (`FileReader` + server fn) e testar `cargo leptos build`; sem lógica de negócio no cliente.
- **Mudança em `AppState`/migration** → atualizar todos os construtores de teste/E2E na mesma task; migration aditiva `0010` sem alterar tabelas existentes.
- **LGPD/dados de fornecedor** → apenas fixtures sintéticas em testes; não versionar planilha real (RNF-023).

## Migration Plan

Não há migração de dados de produção: a migration `0010_ml_pricing_offers.sql` é aditiva (nova tabela com ownership do BC-04) e não toca tabelas/contratos existentes. Rollback = remover rotas/módulo/feature web, reverter a migration (drop da tabela `ml_pricing_offers`) e desfazer as mudanças em `AppState`/`config`/`openapi`/`telemetry`; ofertas persistidas são perdidas somente se a tabela for removida. Passos de execução: (1) confirmar PEND-009..PEND-018 com o dono (T10/T11/início da change; divergência → T08/T09); (2) implementar inside-out (`domain` → `application` → `infrastructure`/migration → `interfaces::http` → `web`); (3) testes/cobertura/E2E; (4) fechar DoD (`fmt`/`clippy`/`test`/coverage/E2E/`cargo leptos build`/memory-check/boundaries/CI); (5) atualizar `AGENTS.md`/backlog/specs e validar `openspec validate ep-107-ml-pricer --strict` antes de archive/merge. A branch de trabalho é `feat/ep-107-ml-pricer`.

## Open Questions

- Confirmação das ressalvas PEND-009..PEND-018 pelo dono no início da execução (fórmula de margem, tarifa/frete, impostos fora, planilha/upsert, divergências, fiscais, acesso compartilhado, upload/export/Catalog, arredondamento/limites). As specs/design/tasks atuais já refletem as hipóteses `[suposição]` aprovadas com ressalva no gate; se a confirmação divergir, registrar T08/T09 e ajustar specs/tasks antes de implementar — não é necessário decidir agora para o breakdown desta change.
