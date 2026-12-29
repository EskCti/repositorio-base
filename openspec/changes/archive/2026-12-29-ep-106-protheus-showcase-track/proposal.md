## Why

O plano de complemento conecta **ideias ↔ método (skills Protheus) ↔ prova real (mock)** e a primeira ação sugerida era README + trilha "Modernização Protheus" no Showcase; o README já foi entregue, mas a trilha ainda não existe. Hoje a vitrine tem apenas as 20 ideias originais (sem as 4 frentes Protheus), o `mock-protheus` só expõe `GET` estáticos (contrato, mas sem demonstrar idempotência nem erro fiscal simulado) e o visitante não consegue entender **problema → método → prova** em uma única tela. Sem isso, a proposta de vitrine técnica para modernização Protheus/ADVPL/TLPP fica só no texto do plano.

## What Changes

- **Showcase expandido para 24 entradas com trilha** (sem alterar as 20 ideias originais):
  - novas entradas `21..24` (trilha Protheus): `API REST TLPP`, `Portal do cliente`, `Modernização strangler` e `Integração Protheus × marketplaces`, com título, resumo, release `R2` e README "Por que esta arquitetura?" editável como qualquer entrada;
  - novo campo `track` (`Portfolio` | `Protheus`), com as entradas `1..20` em `Portfolio` e `21..24` em `Protheus`; `idea_number` passa a aceitar `1..=24`;
  - seed idempotente passa a versionar 24 entradas em `seed/ideas.json`, validando quantidade, unicidade, faixa `1..=24` e coerência `track × idea_number`, preservando o estado das entradas já existentes;
  - migration `0009_showcase_protheus_track.sql` adiciona a coluna `track` (default `Portfolio`), amplia o check de `idea_number` para `1..24` e cria índice por trilha;
  - `GET /api/showcase` ganha filtro opcional `track`; cards/detalhe/edição expõem `track` (imutável na edição); OpenAPI atualizado.
- **Trilha "Modernização Protheus" pública**:
  - novo endpoint público `GET /api/protheus-track` retornando os 4 passos ordenados (`21..24`) com `problem`, `method` (skills Protheus: `req-protheus-discovery`, `req-protheus-migration-strategy`, `backend-protheus-api-tlpp`, `core-protheus-anticorruption`, `test-protheus-contract`), `proof` e link para o detalhe do Showcase;
  - catálogo curado versionado em `seed/protheus_track.json` (embutido e validado no boot/consulta), composto com as entradas `21..24` do Showcase;
  - **prova viva** via ACL HTTP para o `mock-protheus`: contrato (`GET pedidos`/`clientes`), idempotência (`POST pedidos` com `Idempotency-Key`: primeira criação `201`, replay `200` com o mesmo recurso) e erro fiscal simulado (`POST fiscal/validar` com dados da fonte: inválidos/ausentes → `422` `{ "errors": [...] }`; válidos → `200`), traduzidos para o contrato público da trilha;
  - indisponibilidade/timeout do mock retorna `200` com `proof.status = "Unavailable"` e lista de erros, sem derrubar a trilha; nunca inventa `NCM`/`EAN`/`CSOSN`.
- **Mock Protheus como demonstração viva**:
  - `POST /mock/protheus/pedidos` idempotente (`Idempotency-Key` obrigatório; `201` na primeira vez, `200` + `Idempotent-Replay: true` no replay idêntico, `409` em conflito de payload, `400` `{ "errors": [...] }` em validação acumulada);
  - `POST /mock/protheus/fiscal/validar` (NCM/EAN/CSOSN fornecidos pela fonte; `422` `{ "errors": [...] }` para ausentes/inválidos, `200` para válidos);
  - mantém `GET /mock/protheus/pedidos` e `GET /mock/protheus/clientes`, o isolamento do crate e a ausência de credenciais/dados reais.
- **Web (Leptos SSR)**:
  - nova página pública `/protheus` (feature `features/protheus`) mostrando **uma tela** com problema → método → prova em 4 passos, o bloco de prova viva (contrato, idempotência, erro fiscal) e links para `/showcase/{idea}` e `/docs`; estado de carregamento/erro/indisponível e exibição completa dos erros (RN-008);
  - galeria `/showcase` passa a exibir 24 entradas com filtro por trilha (`Portfolio`/`Protheus`) e texto atualizado; detalhe `/showcase/{idea}` aceita `1..=24` e exibe a trilha;
  - item "Trilha Protheus" no shell admin.
- **Mobile (ajuste mínimo de compatibilidade)**:
  - leitura pública do Showcase passa a validar `1..=24` e exibir as entradas da trilha na galeria/detalhe, sem criar tela dedicada da trilha.
- **Testes, CI e documentação**:
  - unitários de VOs/aggregate/seed/filtro/trilha/query e tradução ACL; E2E `showcase_e2e.rs` atualizado (24/track/filtro) e novo `protheus_track_e2e.rs` (prova `Available`, prova `Unavailable` sem 500, OpenAPI);
  - testes unitários/render do web e do mobile ajustados; cobertura domain+application ≥95% no gate existente; `cargo leptos build`; `cargo test -p mobile-dioxus`;
  - atualização de `AGENTS.md` (raiz, `api`, `web-leptos`, `mobile-dioxus`, `mock-protheus`), `docs/planning/portfolio-base/backlog.md` (EP-106), `docs/modeling/portfolio-base/*` (Showcase 24/track, trilha/ACL, DEC-020), `docs/planning/plano-complemento-portfolio-hub.md`, `.env.example` e OpenAPI `/docs`.

## Capabilities

### New Capabilities
- `protheus-track`: trilha pública "Modernização Protheus" no Portfolio Hub — quatro passos (problema/método/prova) ligados às entradas `21..24` do Showcase, contrato público `GET /api/protheus-track`, prova viva do mock Protheus (contrato, idempotência, erro fiscal simulado) com estado indisponível gracioso e página web `/protheus`.
- `protheus-mock`: contrato observável do mock Protheus isolado — consultas de pedidos/clientes, criação idempotente de pedido por `Idempotency-Key` e validação fiscal simulada com dados fornecidos pela fonte (sem inventar valores fiscais), sem credenciais/dados reais.

### Modified Capabilities
- `showcase`: seed idempotente e domínio passam a cobrir 24 entradas (`1..=24`) com trilha (`Portfolio`/`Protheus`), preservando as 20 originais; leitura pública ganha filtro por `track` e expõe `track` no contrato; detalhe/edição preservados para `1..=24`.
- `mobile-dioxus`: leitura pública do Showcase no mobile passa a validar `1..=24` e exibir as entradas da trilha Protheus na galeria e no detalhe.

## Impact

- **Backend (Showcase)**: `crates/api/src/modules/showcase/{domain,application,infrastructure,interfaces/http}` — `IdeaNumber` (`1..=24`), `ShowcaseTrack`, `ShowcaseEntry`/DTOs/read models com `track`, `SeedShowcaseUseCase` (24 entradas), filtro/serviço de trilha, `ProtheusTrackStep`/`GetProtheusTrackQuery`, porta `ProtheusTrackProofPort` + `HttpProtheusTrackProofAdapter` (ACL ao mock, reutilizando `MOCK_PROTHEUS_URL` do `GatewaySettings`, timeout curto, propagação `traceparent`) e handler `GET /api/protheus-track`; `crates/api/src/openapi/mod.rs` (novo path/schemas e descrições `1..=24`/`track`); `crates/api/src/telemetry` (span `protheus_track_proof`; rotas já cobertas por métricas/traces via `MatchedPath`).
- **Banco**: `migrations/0009_showcase_protheus_track.sql` (coluna `track`, check `1..24`, índice); nenhuma alteração destrutiva das 20 entradas existentes (coluna com default `Portfolio`).
- **Seed**: `seed/ideas.json` (24 entradas com `track`) e novo `seed/protheus_track.json` (4 passos curados com `idea_number`, `title`, `problem`, `method`, `proof`); `SHOWCASE_SEED_ON_BOOT=1` continua idempotente.
- **Mock Protheus**: `crates/mock-protheus/src/lib.rs` (estado em memória com `std::sync::Mutex` + contador sequencial para idempotência; novos handlers `POST /mock/protheus/pedidos` e `POST /mock/protheus/fiscal/validar`; `400/409/422` no envelope `{ "errors": [...] }`); sem novas dependências (o crate já tem `serde_json`/`tokio`) e sem compartilhar domínio.
- **Web**: `crates/web-leptos/src/features/showcase` (filtro `track`, textos e modelos `1..=24`), nova `features/protheus` (`domain`, `application`, `infrastructure` server fn `GET /api/protheus-track`, `presentation` página `/protheus`), rota em `app.rs` e item em `shared/shell_navigation.rs`.
- **Mobile**: `crates/mobile-dioxus/src/features/showcase` (validação `1..=24`, modelos com `track`, textos) e testes `unit`/`render`/`e2e_flows` ajustados; nenhuma nova tela ou endpoint autenticado.
- **API/OpenAPI**: `GET /api/showcase` (filtro `track` + campo `track` nos DTOs), `GET/PUT /api/showcase/{idea}` (`1..=24`, `track` somente leitura) e novo `GET /api/protheus-track` público; nenhum endpoint existente é removido.
- **Config/env**: sem nova variável obrigatória; `MOCK_PROTHEUS_URL` (já existente) é reutilizada pela prova viva; `.env.example` atualizado apenas em comentários (24 entradas/trilha).
- **Dependências**: sem novas crates externas previstas (`reqwest`, `serde`, `utoipa`, `uuid`, `tokio` já presentes nos crates envolvidos); `mock-protheus` pode precisar de `tokio` (sync) para o estado idempotente em memória.
- **Testes/CI**: `crates/api/tests/showcase_e2e.rs` atualizado e `crates/api/tests/protheus_track_e2e.rs` novo (mock stub em porta efêmera); testes unitários do mock; testes do web/mobile; gate de cobertura `api` (domain+application) e mobile ≥95%; `cargo fmt/clippy/test --workspace`, `bash scripts/check-memory-rs.sh`, `cargo leptos build`.
- **Docs**: `AGENTS.md` (raiz e crates), `docs/planning/portfolio-base/backlog.md` (EP-106), `docs/modeling/portfolio-base/{ddd-strategic-model,ddd-tactical-model,ddd-operational-notes}.md`, `docs/planning/plano-complemento-portfolio-hub.md`, `crates/mock-protheus/AGENTS.md`.
- **Skills a consultar na implementação**: `config-sqlx-rs`, `core-value-object-rs`, `core-entity-rs`, `core-repository-rs`, `core-dto-rs`, `core-use-case-rs`, `core-query-cqrs-rs`, `backend-data-rs`, `backend-controller-rs`, `api-docs-rs`, `frontend-entity-leptos`, `frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`, `backend-dioxus-api-client-rs`, `core-dioxus-screen-rs`, `core-dioxus-widget-rs`, `test-unit-rs`, `test-e2e-rs`, `test-dioxus-unit-rs`, `test-dioxus-e2e-rs`, `config-cicd-rs`, `config-docker-rs`, `config-agents-md`.
- **Fora de escopo**: integração real com Protheus/ADVPL/TLPP ou ERP externo (sem credenciais reais), escrita/ajuste no ERP, edição dos metadados curados da trilha via UI (problema/método/prova vivem no seed), novos endpoints no Gateway (a prova viva fica na trilha via ACL própria), autenticação na trilha, tela mobile dedicada da trilha, exportação PDF/CSV da trilha, dashboards/alertas de prova e qualquer mudança nas 20 ideias originais ou nos contratos de Catalog/Identity/Bulk/Flags/PDF/Gateway.
