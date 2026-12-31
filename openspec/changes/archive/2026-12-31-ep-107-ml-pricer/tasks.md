## 1. Preparação e confirmação de ressalvas

- [x] 1.1 Confirmar com o dono as ressalvas PEND-009..PEND-018 (fórmula de margem, tarifa/frete, impostos fora, planilha/upsert, critérios/severidade de divergência, formatos fiscais, acesso compartilhado, upload/export/Catalog, arredondamento e limites), registrando o resultado datado em `docs/discovery/ml-pricer/validation.md` e no change; se houver divergência, abrir T08/T09 e atualizar `specs/ml-pricing/spec.md`, `design.md` e `tasks.md` antes de qualquer código; verificar registro datado, `openspec validate ep-107-ml-pricer --strict` e nenhuma pendência crítica sem decisão antes de iniciar a implementação
  - **Skill:** `.opencode/skills/validation-quality-gate/SKILL.md` (`validation-quality-gate`), `.opencode/skills/req-agile-planning/SKILL.md` (`req-agile-planning`)
  - **Agent:** `.opencode/agent/delivery-planner.md` (`delivery-planner`)
  - **Verificação:** registro de confirmação no change/docs + `openspec validate ep-107-ml-pricer --strict`

## 2. Backend — domínio e portas (`ml_pricing/domain`)

- [x] 2.1 `domain:vo` Criar `crates/api/src/modules/ml_pricing/domain/value_objects.rs` com `OfferId`, `OfferCode` (trim+maiúsculas, 1..=64), `ProductTitle` (trim, 2..=200), `Money` (centavos `i64`, sem `f64`), `BasisPoints` (`u32`, 0..=10.000), `SupplierCost` (≥0), `MarketplaceFee` (`percent_bps` + `fixed_cents` ≥0), `ShippingCost` (≥0), `SalePrice` (>0), `TargetMargin` (0..=10.000), `Ncm` (8 dígitos), `Ean` (8/12/13/14 dígitos), `Csosn` (3 dígitos), `TaxData` (opcionais, campo vazio = ausente, sem default), `OfferStatus` (`Active`/`Inactive`), `DivergenceKind` e `DivergenceSeverity`, retornando `DomainResult` com a lista completa de erros (RN-010/RN-014/RN-015) e testes mínimos de limites/normalização; verificar `cargo test -p api --lib modules::ml_pricing::domain::value_objects` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-value-object-rs/SKILL.md` (`core-value-object-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::domain::value_objects` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 2.2 `domain:entity` Criar o aggregate root `Offer` em `crates/api/src/modules/ml_pricing/domain/entities.rs` (id, code, title, supplier_cost, fee, shipping_cost, current_price, target_margin, tax_data, status, created_at/updated_at) com `create`/`reconstitute`/`update_*`/`activate`/`deactivate`, validação acumulada (`DomainErrors`, RN-008/RN-014), `code` normalizado, timestamps recebidos do use case e `tax_data` nunca preenchido por default (RN-015); criar também as structs de eventos internos `OfferUpdated`/`OfferDivergenceDetected` em `domain/events.rs` sem bus (DEC-028); verificar `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-entity-rs/SKILL.md` (`core-entity-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 2.3 `domain:repository` Definir em `crates/api/src/modules/ml_pricing/domain/ports.rs` as portas assíncronas `OfferRepository` (`save`, `find_by_id`, `find_by_code`, `delete`), `OfferReadRepository` CQRS (`list`, `find_detail`, `list_divergences`), `OfferImportPort` (`parse_csv(bytes) -> Vec<ImportRow>`) e a porta futura `MarketplaceCatalogPort` (somente leitura, sem adapter no MVP/RN-019), com tipos de domínio `PageQuery`, `Page<T>`, filtros, `OfferSummary`, `OfferDetail`, `DivergenceView`, `ImportRow`/`ImportRowError`; manter o domínio sem Axum/sqlx; verificar `cargo check -p api` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-repository-rs/SKILL.md` (`core-repository-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo check -p api` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 2.4 `domain:service` Implementar o domain service puro `MarginCalculator` em `crates/api/src/modules/ml_pricing/domain/services.rs` com aritmética inteira (`i128` intermediário, sem `f64`): `you_receive = preço − tarifa% − tarifa_fixa − frete`, `profit = you_receive − custo`, `margin_bps = round_half_up(profit*10000/preço)`, `suggested_price = round_half_up((custo+frete+tarifa_fixa)*10000/(10000−fee_bps−target_margin_bps))`, arredondamento half-up determinístico e denominador ≤0 → `DomainErrors` (RN-011/RN-012/RN-013); cobrir cenários A/B/C/D/E/F em testes unitários; verificar `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-domain-service-rs/SKILL.md` (`core-domain-service-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 2.5 `domain:service` Implementar o domain service puro `DivergencePolicy` em `crates/api/src/modules/ml_pricing/domain/divergence.rs` com RN-016: `Loss` (lucro <0) `Critical`; `MarginBelowTarget` (margem < alvo com lucro ≥0) `High` se gap ≥500 bps e `Medium` se <500 bps; `MissingCost` (custo=0) `Medium`; `MissingTaxData` `Low`; `InvalidTaxData` diagnóstico `Low`; sem I/O, retornando a lista de divergências; cobrir cenários E/F/G e limiar de 500 bps; verificar `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-domain-service-rs/SKILL.md` (`core-domain-service-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 2.6 `test:unit` Expandir os testes de domínio de `ml_pricing` cobrindo os cenários A–H de `docs/discovery/ml-pricer/{elicitation,domain-model}.md`: oferta válida, custo zero, `NCM=123`/`EAN=123`/`CSOSN=12` → 3 erros acumulados, preço ≤0/margem >100%/tarifa >100% → lista completa, `tax_data` vazio permanece `None`, `code` normalizado, valores exatos de "você recebe"/lucro/margem/preço sugerido (A/B/C/E/F), erro D, severidades E/F/G e imutabilidade/eventos; verificar `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::domain` e `cargo clippy -p api --all-targets -- -D warnings`

## 3. Backend — aplicação (`ml_pricing/application`)

- [x] 3.1 `app:dto` Criar em `crates/api/src/modules/ml_pricing/application/dto.rs` os DTOs com `serde` + `ToSchema` (utoipa) em centavos/bps e campos `snake_case`: `OfferInDTO`, `OfferOutDTO`, `OfferSummaryDTO`, `PricingSimulationInDTO/OutDTO`, `OfferImportReportDTO`/`ImportRowErrorDTO`, `DivergenceOutDTO`/`DivergenceReportDTO`, parâmetros de listagem/filtros/paginação, com testes de serialização/desserialização; verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-dto-rs/SKILL.md` (`core-dto-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.2 `app:usecase` Criar `CreateOfferUseCase`, `UpdateOfferUseCase` e `DeleteOfferUseCase` em `crates/api/src/modules/ml_pricing/application/{create_offer,update_offer,delete_offer}.rs` (ou equivalente modular) via `OfferRepository`: validar VOs/aggregate com lista completa de erros (RN-008/RN-014), normalizar `code`, garantir `code` único (conflito de domínio → 409), tratar oferta inexistente (404) e respeitar `AuthUser` (RN-018); incluir helpers de classificação de erros (`is_not_found`/`is_conflict`/`is_database_error`/`message_list`); verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-use-case-rs/SKILL.md` (`core-use-case-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.3 `app:usecase` Criar `SimulatePricingUseCase` em `crates/api/src/modules/ml_pricing/application/simulate_pricing.rs`: validar a entrada com os VOs (lista completa, sem persistir), chamar `MarginCalculator` e `DivergencePolicy` e retornar `PricingSimulationOutDTO` (você recebe, lucro, margem bps, preço sugerido, divergências), propagando erro de domínio no cenário D; verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-use-case-rs/SKILL.md` (`core-use-case-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.4 `app:query` Criar `GetOfferQuery` e `ListOffersQuery` em `crates/api/src/modules/ml_pricing/application/` usando `OfferReadRepository` e os domain services: detalhe com cálculo e divergências; listagem paginada/filtrada por `code`/título/`status`/`severity` com margem/preço sugerido/divergências e validação de paginação/filtros inválidos (400); verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-query-cqrs-rs/SKILL.md` (`core-query-cqrs-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.5 `app:query` Criar `ListDivergencesQuery` em `crates/api/src/modules/ml_pricing/application/list_divergences.rs`: paginada e filtrada por `severity`/`kind` via `OfferReadRepository::list_divergences`, com ordenação estável, validação dos filtros/paginação e link/ids da oferta; verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-query-cqrs-rs/SKILL.md` (`core-query-cqrs-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.6 `app:usecase` Criar `ImportOffersUseCase` em `crates/api/src/modules/ml_pricing/application/import_offers.rs`: usar `OfferImportPort::parse_csv`, validar cada linha/coluna com `Offer`/VOs acumulando erros (RN-014), fazer upsert por `code` das linhas válidas via `OfferRepository` (linha inválida não persiste parcialmente), respeitar `PRICING_IMPORT_MAX_ROWS` (400) e retornar `OfferImportReportDTO` (`totalRows`/`acceptedRows`/`rejectedRows`/`errors[{line,field,message}]`); verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/core-use-case-rs/SKILL.md` (`core-use-case-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.7 `test:unit` Criar testes unitários com fakes de `ml_pricing/application`: CRUD de oferta (duplicidade 409, inexistente 404, erros acumulados), simulação sem persistência (A/B/C/D/E/F), listagem/filtros/paginação e `ListDivergencesQuery` (severidade/kind, oferta sem divergência não aparece, vazio); verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 3.8 `test:unit` Criar testes unitários de `ImportOffersUseCase` com fake de `OfferImportPort`/`OfferRepository`: linha válida aceita, linha inválida rejeitada com 3 erros fiscais (cenário H) sem persistir parcialmente, upsert por `code`, relatório por linha/campo, cabeçalho inválido/vazio e limite de linhas; verificar `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::application` e `cargo clippy -p api --all-targets -- -D warnings`

## 4. Backend — infraestrutura, persistência e API (`ml_pricing/infrastructure` e `interfaces::http`)

- [x] 4.1 `infra:adapter` Implementar `CsvOfferImportSource` (ACL CSV) em `crates/api/src/modules/ml_pricing/infrastructure/csv_offer_import_source.rs`: cabeçalho canônico de 11 colunas (`code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn`), aceitar `,`/`;` conforme cabeçalho, UTF-8/BOM, linhas vazias/duplicadas, conversão determinística de moeda (`100.00`/`100,00`/`R$ 176,47`) e percentual (`12`/`12%`/`12,5`) para centavos/bps sem `f64`, erros por linha/campo e limites configuráveis; cobrir parser com CSV de amostra e casos de borda em testes unitários; verificar `cargo test -p api --lib modules::ml_pricing::infrastructure` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/backend-data-rs/SKILL.md` (`backend-data-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::infrastructure` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.2 `infra:config` Adicionar `PricingSettings` (`PRICING_IMPORT_MAX_BYTES` default 2 MiB e `PRICING_IMPORT_MAX_ROWS` default 10.000, valores positivos/erro explícito no boot) e `PricingRuntime` em `crates/api/src/config.rs`/`crates/api/src/lib.rs` (`AppState`), integrar em `Settings::from_env`, atualizar construtores de teste/E2E e `.env.example`; verificar `cargo test -p api --lib config` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/config-new-module-rs/SKILL.md` (`config-new-module-rs`), `.opencode/skills/config-sqlx-rs/SKILL.md` (`config-sqlx-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib config` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.3 `infra:migration` Criar `migrations/0010_ml_pricing_offers.sql` com a tabela `ml_pricing_offers` (id uuid pk, code text unique/normalizado, title, supplier_cost_cents, fee_percent_bps, fee_fixed_cents, shipping_cost_cents, current_price_cents, target_margin_bps, ncm/ean/csosn nullable sem default, status `Active`/`Inactive`, created_at/updated_at, checks de faixa e índices auxiliares; sem FK/join cross-BC, DEC-029); verificar aplicação da migration embutida em Postgres local (quando `DATABASE_URL` disponível), `cargo check -p api` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/config-sqlx-rs/SKILL.md` (`config-sqlx-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** migration aplicada via `sqlx::migrate!` em Postgres local + `cargo check -p api` + `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.4 `infra:persistence` Implementar `SqlxOfferRepository` (escrita: `save`, `find_by_id`, `find_by_code`, `delete`; mapeamento row↔`Offer`; `23505` no `code` → `offer code already exists`) e `SqlxOfferReadRepository` (CQRS: `list`, `find_detail`, `list_divergences` com filtros/paginação, usando `MarginCalculator`/`DivergencePolicy` sem duplicar regra em SQL), no schema `ml_pricing_offers`; cobrir mapeamentos e classificação de erros em testes; verificar `cargo test -p api --lib modules::ml_pricing::infrastructure` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/backend-data-rs/SKILL.md` (`backend-data-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::infrastructure` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.5 `interface:controller` Criar as rotas/handlers Axum em `crates/api/src/modules/ml_pricing/interfaces/http/` com `AuthUser`: `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, `POST /api/pricing/import` (multipart campo `file`, `text/csv`, `DefaultBodyLimit` → 413), `GET /api/pricing/divergences`; status 201/200/204/400/401/404/409/413 com `{ "errors": [...] }` (RN-008), handlers finos, composição dos adapters a partir do `AppState` e registro das rotas em `crates/api/src/lib.rs`; verificar `cargo test -p api --lib modules::ml_pricing::interfaces` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/backend-controller-rs/SKILL.md` (`backend-controller-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib modules::ml_pricing::interfaces` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.6 `interface:docs` Anotar DTOs (`ToSchema`) e handlers (`#[utoipa::path]`, tag `ml-pricing`, `security(("bearer_auth" = []))`, descrições de auth/erros) e registrar paths/schemas no agregador `crates/api/src/openapi/mod.rs`; cobrir presença das rotas/schemas/tag em teste do OpenAPI; verificar `cargo test -p api --lib openapi` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/api-docs-rs/SKILL.md` (`api-docs-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib openapi` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.7 `infra:observability` Adicionar em `crates/api/src/telemetry/metrics.rs` os contadores `pricing_offers_changes_total{action}`, `pricing_divergences_detected_total{kind}` e `pricing_import_rows_total{result}` em `/metrics`, instrumentar os spans `pricing_calculate`/`pricing_import` com atributos e `telemetry::spans::record_error` em falha (herdando `traceparent` da requisição), e confirmar `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS` no `.env.example`; cobrir render/record em testes de telemetria; verificar `cargo test -p api --lib telemetry` e `cargo clippy -p api --all-targets -- -D warnings`
  - **Skill:** `.opencode/skills/config-cicd-rs/SKILL.md` (`config-cicd-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p api --lib telemetry` e `cargo clippy -p api --all-targets -- -D warnings`

- [x] 4.8 `test:e2e` Criar `crates/api/tests/ml_pricing_e2e.rs` (Postgres real, JWT HS256, skip sem `DATABASE_URL` como `flags_e2e.rs`): 401 sem token/inválido; CRUD 201/200/204/400/404/409; validação acumulada (cenário H); simulate 200 A/B/C/E/F e erro D 400; import 200 com relatório H, 400 cabeçalho/linhas, 413 bytes; divergences com filtros/paginação e estado vazio; `/docs` com tag `ml-pricing`; `/metrics` com `pricing_*`; verificar `DATABASE_URL=postgres://postgres:postgres@localhost:5432/portfolio_base cargo test -p api --test ml_pricing_e2e`
  - **Skill:** `.opencode/skills/test-e2e-rs/SKILL.md` (`test-e2e-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `DATABASE_URL=... cargo test -p api --test ml_pricing_e2e`

## 5. Web Leptos — precificador (`crates/web-leptos/src/features/ml_pricing`)

- [x] 5.1 `interface:entity` Criar em `crates/web-leptos/src/features/ml_pricing/domain` os modelos/DTO espelho `OfferSummary`, `OfferDetail`, `OfferForm`, `PricingCalculation`, `DivergenceItem`, `DivergenceReport`, `ImportReport`, enums de status/severidade/kind e helpers de exibição/parse (R$/%, centavos/bps; validação de apresentação apenas, sem regra de negócio) com `serde` e testes unitários; verificar `cargo test -p web-leptos` e `cargo build -p web-leptos`
  - **Skill:** `.opencode/skills/frontend-entity-leptos/SKILL.md` (`frontend-entity-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p web-leptos` e `cargo build -p web-leptos`

- [x] 5.2 `interface:usecase` Criar em `crates/web-leptos/src/features/ml_pricing/application` a porta `IPricingApi` e os use cases de UI `ListOffersUseCase`, `GetOfferUseCase`, `SaveOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase`, `ImportOffersUseCase`, `ListDivergencesUseCase`, orquestrando os repositórios HTTP e preservando `{ "errors": [...] }` (RN-008) em `DomainErrors`; verificar `cargo test -p web-leptos` e `cargo build -p web-leptos`
  - **Skill:** `.opencode/skills/frontend-usecase-leptos/SKILL.md` (`frontend-usecase-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p web-leptos` e `cargo build -p web-leptos`

- [x] 5.3 `interface:repository` Implementar `HttpPricingApi` em `crates/web-leptos/src/features/ml_pricing/infrastructure` com server fns (`#[server]`, reqwest server-side, Bearer do token de sessão, envelope `ApiResponse`) contra `/api/pricing/*`, incluindo upload multipart CSV no padrão do Bulk (`FileReader` no wasm) e mapeamento de erros `{ "errors": [...] }`; sem chamar domínio in-process (DEC-015); verificar `cargo build -p web-leptos` e `cargo test -p web-leptos`
  - **Skill:** `.opencode/skills/frontend-repository-leptos/SKILL.md` (`frontend-repository-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo build -p web-leptos` e `cargo test -p web-leptos`

- [x] 5.4 `interface:page` Criar em `crates/web-leptos/src/features/ml_pricing/presentation` as páginas `/pricing` (painel/lista de margens com filtros, paginação, colunas de margem/sugerido e estado vazio com CTAs), `/pricing/offers/:id` (detalhe/edição, bloco de cálculo e divergências, ações salvar/simular/excluir) e `/pricing/divergences` (filtros por severidade/tipo, tabela e link ao detalhe), seguindo o shell existente, acessibilidade WCAG 2.2 AA e exibição completa de erros; verificar `cargo test -p web-leptos` e `cargo build -p web-leptos`
  - **Skill:** `.opencode/skills/frontend-page-leptos/SKILL.md` (`frontend-page-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p web-leptos` e `cargo build -p web-leptos`

- [x] 5.5 `interface:form-web` Criar os formulários de criação/edição de oferta (`/pricing/offers/new` e edição no detalhe) com conversão R$/percentual → centavos/bps, campos fiscais opcionais sem default, lista completa de erros por campo/topo e o formulário de importação assistida em `/pricing/import` (upload/colagem CSV + relatório `line`/`field`/`message`), com validação de apresentação apenas (DEC-015), labels/foco/erros associados (WCAG 2.2 AA); verificar `cargo test -p web-leptos` e `cargo leptos build`
  - **Skill:** `.opencode/skills/frontend-form-leptos/SKILL.md` (`frontend-form-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p web-leptos` e `cargo leptos build`

- [x] 5.6 `interface:shell` Adicionar o item "Precificador" em `crates/web-leptos/src/shared/shell_navigation.rs` e registrar as rotas `/pricing`, `/pricing/offers/new`, `/pricing/offers/:id`, `/pricing/import` e `/pricing/divergences` em `crates/web-leptos/src/app.rs` sob `RequireAuth` (sem rotas públicas nem mobile, RN-018/DEC-030); verificar `cargo build -p web-leptos` e `cargo leptos build`
  - **Skill:** `.opencode/skills/config-shared-web-leptos/SKILL.md` (`config-shared-web-leptos`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo build -p web-leptos` e `cargo leptos build`

- [x] 5.7 `test:unit` Criar testes unitários/render da feature web: use cases UI e mapeamento de DTO/erros `{ "errors": [...] }`, formatação centavos→R$/bps→%, estado vazio, filtros e renderização das páginas/estados quando aplicável; verificar `cargo test -p web-leptos` e `cargo leptos build`
  - **Skill:** `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo test -p web-leptos` e `cargo leptos build`

## 6. Fechamento do EP-107

- [x] 6.1 `test:coverage` Rodar `cargo llvm-cov -p api --lib --summary-only --fail-under-lines 95 --ignore-filename-regex '(identity|catalog|showcase|gateway|bulk|flags|pdf|ml_pricing)/(infrastructure|interfaces)'` e garantir ≥95% lines em `crates/api/src/modules/ml_pricing/{domain,application}`, anexando o resumo ao PR; verificar comando de cobertura verde e sem regressão dos demais BCs
  - **Skill:** `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** comando `cargo llvm-cov ...` retorna sucesso com ≥95% em `ml_pricing/{domain,application}`

- [x] 6.2 `test:e2e` Exercitar o fluxo crítico ponta a ponta em `crates/api/tests/ml_pricing_e2e.rs` (ou E2E adicional): login → importar CSV (ou criar oferta) → painel de margens → detalhe/simulação/preço sugerido → divergências; validar 401, `{ "errors": [...] }`, cenários A–H e relatório de importação; verificar `DATABASE_URL=... cargo test -p api --test ml_pricing_e2e`
  - **Skill:** `.opencode/skills/test-e2e-rs/SKILL.md` (`test-e2e-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `DATABASE_URL=... cargo test -p api --test ml_pricing_e2e`

- [x] 6.3 `quality:ci-verify` Rodar `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (com `DATABASE_URL` para os E2E), `cargo leptos build` e confirmar o CI verde; ajustar o workflow apenas se o novo E2E/gate de cobertura não for descoberto automaticamente (RNF-022); verificar todos os comandos com saída 0
  - **Skill:** `.opencode/skills/config-cicd-rs/SKILL.md` (`config-cicd-rs`), `.opencode/skills/test-e2e-rs/SKILL.md` (`test-e2e-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` + `cargo leptos build`

- [x] 6.4 `quality:memory-leak` Rodar `bash scripts/check-memory-rs.sh` e confirmar ausência de findings críticos no fechamento do épico (RNF-025); verificar também `bash scripts/check-mobile-boundaries.sh` (mobile inalterado) e `GET /health` = 200 com a API local
  - **Skill:** `.opencode/skills/config-cicd-rs/SKILL.md` (`config-cicd-rs`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** `bash scripts/check-memory-rs.sh`, `bash scripts/check-mobile-boundaries.sh` e `GET /health` = 200

- [x] 6.5 `docs:agents` Atualizar `AGENTS.md` (raiz, `crates/api`, `crates/web-leptos`), `docs/planning/portfolio-base/backlog.md` (status do EP-107 e tasks executadas), `docs/modeling/portfolio-base/*` se houver decisão/ajuste registrado e as specs/change `ep-107-ml-pricer`; não versionar planilha real/dados de fornecedor (RNF-023) e manter a rastreabilidade RF-015..RF-023/RN-010..RN-019; verificar diff dos documentos, `cargo test -p api --lib openapi` e `openspec validate ep-107-ml-pricer --strict`
  - **Skill:** `.opencode/skills/config-agents-md/SKILL.md` (`config-agents-md`), `.opencode/skills/api-docs-rs/SKILL.md` (`api-docs-rs`), `.opencode/skills/openspec-validate-dependencies/SKILL.md` (`openspec-validate-dependencies`)
  - **Agent:** `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** diff de docs/AGENTS/backlog + `cargo test -p api --lib openapi` + `openspec validate ep-107-ml-pricer --strict`

- [x] 6.6 `quality:review` Executar a auditoria final do DoD com o quality gate reviewer (rastreabilidade RF/RN→teste sem órfãos, fronteiras `domain`/`application` sem Axum/sqlx/reqwest, erros sempre em lista completa `{ "errors": [...] }`, cobertura ≥95% domain+app, E2E do fluxo crítico, CI/memory-check, docs/AGENTS/backlog atualizados) e anexar o relatório (veredito Aprovado/Aprovado com ressalvas/Rejeitado, achados por severidade, comandos executados); devolver ao `ddd-implementer` e corrigir qualquer achado antes do archive/merge; verificar relatório publicado, todos os gates verdes e `openspec validate ep-107-ml-pricer --strict`
  - **Skill:** `.opencode/skills/validation-quality-gate/SKILL.md` (`validation-quality-gate`), `.opencode/skills/test-unit-rs/SKILL.md` (`test-unit-rs`), `.opencode/skills/test-e2e-rs/SKILL.md` (`test-e2e-rs`), `.opencode/skills/config-cicd-rs/SKILL.md` (`config-cicd-rs`)
  - **Agent:** `.opencode/agent/quality-reviewer.md` (`quality-reviewer`) — correções devolvidas ao `.opencode/agent/ddd-implementer.md` (`ddd-implementer`)
  - **Verificação:** relatório de revisão com veredito aprovado + `openspec validate ep-107-ml-pricer --strict`
