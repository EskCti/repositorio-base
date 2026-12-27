## Why

O R1 já entregou Gateway, Bulk Process, Feature Flags, PDF e Observabilidade, mas o último item do roadmap R1 — **EP-100 Mobile Dioxus** — segue fora do repositório. Hoje o Portfolio Hub só é acessível via web admin (SSR); não existe app mobile que prove a stack Rust full-stack (Axum + Leptos + Dioxus), consuma o contrato HTTP público/autenticado da API em fluxo real de login, perfil, projetos e vitrine, nem demonstre guards de rota, tratamento completo de `{errors:[...]}` (RN-008) e sucesso/erro de ponta a ponta em outra superfície de entrega. Além disso, a API não expõe `GET /api/projects/{id}`, o que impede o mobile de carregar detalhe/edição de projeto pelo contrato real (o web admin contorna filtrando a listagem, perdendo `description`/`archived_at`).

## What Changes

- **Catalog backend — detalhe de projeto por ID**:
  - novo `GET /api/projects/{id}` com Bearer JWT (`AuthUser`), retornando `200` com `ProjectOutDTO` (inclui `description`, `status`, período, `archived_at`, `owner_id`, `team_ids`, `tech_ids`), `401` sem token e `404` com `{ "errors": [...] }` para projeto inexistente;
  - registro no agregador OpenAPI (`/docs` e `/api-docs/openapi.json`) e cobertura unitária/E2E.
- **Novo crate `crates/mobile-dioxus`** no workspace Cargo:
  - app Dioxus 0.7 (iOS/Android via WebView, com build desktop para desenvolvimento), estrutura Clean Architecture por feature (`identity`, `catalog`, `showcase`) com camadas `domain`/`application`/`infrastructure`/`presentation`;
  - `domain` e `application` sem dependências de Dioxus/HTTP/plataforma; reutilização de `shared_kernel::DomainResult`/`DomainErrors`;
  - features de build separadas para renderer (`desktop`/`mobile`, habilitando `dioxus/launch`) e núcleo multiplataforma, permitindo `cargo check/clippy/test -p mobile-dioxus` no host (CI Linux) sem toolchain Android/iOS.
- **API client tipado** (`backend-dioxus-api-client-rs`):
  - cliente HTTP com `reqwest` (json + rustls), `DUX_API_BASE_URL` (compile-time/`DEFAULT_BASE_URL`) com construtor injetável para testes e `Authorization: Bearer <token>` via porta `TokenProvider`;
  - mapeamento de `{ "errors": [...] }` para `ApiError::External(Vec<String>)` e `ApiError::Unauthorized(Vec<String>)` preservando a lista completa (RN-008);
  - `401` em chamada autenticada invalida a sessão via porta `SessionInvalidatorPort`; `401` do login apenas retorna os erros e permanece no login;
  - retry com backoff/atraso injetável apenas para GET em `5xx`/timeout (máx. 2), sem retry para `4xx`; tratamento explícito de `204` no logout; cache em memória apenas para leituras públicas do Showcase.
- **Identity mobile**:
  - `SessionManager`/`SessionState` na aplicação (puro, testável) com portas `SessionStoragePort`, `TokenProvider` e `SessionInvalidatorPort`; `SessionStoragePort` com adapter in-memory no EP-100 (sem persistência entre reinícios);
  - `AuthStore` (Dioxus) como wrapper reativo de signals sobre o `SessionManager`, com subscription para limpar sessão e redirecionar em `401`;
  - `LoginScreen` (`POST /api/auth/login`, com entrada para a vitrine pública) e `ProfileScreen` (`GET/PUT /api/me`, com ação de logout), exibindo todas as mensagens de erro em lista.
- **Catalog mobile (leitura + formulário)**:
  - `HomeScreen` com resumo de saúde (`GET /api/health-dashboard`: `total_projects`, `by_status`, `by_team`, `by_technology`);
  - `ProjectsListScreen` com filtro por status e paginação (`GET /api/projects`);
  - `ProjectDetailScreen` (`GET /api/projects/{id}`);
  - `ProjectFormScreen` para criar (`POST /api/projects`) e editar (`PUT /api/projects/{id}`), com validação local mínima (nome e `owner_id` obrigatórios; período opcional com `start <= end`), datas vazias enviadas como `null`, `description` preservada a partir do detalhe, `status` enviado apenas se alterado e projeto `Archived` somente leitura.
- **Showcase mobile (público, leitura)**:
  - `ShowcaseGalleryScreen` com filtro por release/status e paginação (`GET /api/showcase`);
  - `ShowcaseDetailScreen` por número da ideia (`GET /api/showcase/{idea}`, validando `1..=20` antes da chamada) com README e link de demo;
  - acesso sem autenticação, preservado mesmo com guard global nas demais rotas.
- **Navegação, estado e UI**:
  - rotas tipadas (`dioxus-router`) para Login, Home, Perfil, Projetos (lista/detalhe/novo/edição) e Showcase (galeria/detalhe), com `/projects/new` antes da rota dinâmica;
  - guards `PrivateRoute`/`PublicOnlyRoute` reativos ao estado de sessão; rotas privadas sem sessão redirecionam para `/login`; autenticado em `/login` vai para Home;
  - composition root (`AppServices`) em `app.rs` fornecendo use cases/portas via contexto; shell mobile com navegação inferior (Portfólio, Showcase, Perfil), estados de carregamento/vazio e widget `ErrorList` renderizando a lista completa de erros.
- **Testes, CI e documentação**:
  - testes unitários de domínio/aplicação (≥95% lines) e de telas/widgets (render com `dioxus-ssr`), sem device code; teste de fronteira arquitetural (sem Dioxus/reqwest em `domain`/`application`);
  - testes E2E de contrato dos fluxos críticos (login sucesso/401, invalidação em 401 autenticado, logout/204, listagem paginada, detalhe/criação/edição de projeto, showcase público/filtros/detalhe/400/404, retry 503→200) contra stub HTTP local; guards testados em unit/render, não no E2E de contrato;
  - gate de cobertura de `mobile-dioxus` no CI (excluindo `infrastructure`/`presentation`/`services`/`navigation`/`widgets`/`shared`/`app.rs`/`main.rs`), `Dockerfile`/`Cargo.lock` atualizados para o novo membro e workflow nativo (Android/iOS) apenas manual/tag, sem segredos de assinatura no PR;
  - atualização de `.env.example`, `AGENTS.md` (raiz e novo crate), `scripts/check-memory-rs.sh` e `docs/planning/portfolio-base/backlog.md`.

## Capabilities

### New Capabilities
- `mobile-dioxus`: app mobile Dioxus que consome a API do Portfolio Hub, cobrindo login/guard de sessão, perfil, dashboard, projetos (lista/detalhe/formulário) e vitrine pública (galeria/detalhe), com cliente HTTP tipado, preservação de `{errors:[...]}`, testes unitários/E2E e pipeline de build mobile.

### Modified Capabilities
- `catalog`: adiciona o contrato de leitura detalhada de projeto por ID (`GET /api/projects/{id}`, autenticado, `200`/`401`/`404`, envelope `{ "errors": [...] }`) e atualiza o contrato REST do Catalog para incluir esse endpoint.

## Impact

- **Backend**: `crates/api/src/modules/catalog/interfaces/http/{mod.rs,handlers.rs}` (rota/handler `GET /api/projects/{id}`), `crates/api/src/openapi/mod.rs` (registro do path), testes unitários/E2E em `crates/api` (sem migration/schema novo).
- **Novo crate**: `crates/mobile-dioxus` (`src/{app,lib,main}.rs`, `features/{identity,catalog,showcase}`, `navigation/`, `shared/`, `widgets/`, `services/`, `assets/style.css`, `tests/`), adicionado a `[workspace].members`.
- **Dependências**: `dioxus` 0.7.x (pinado com `dioxus-router`/`dioxus-ssr` na mesma série; features núcleo + `launch` sob renderer), `reqwest` (json + rustls), `shared-kernel`, `serde`, `serde_json`, `async-trait`, `tokio`; sem crates de domínio/sqlx no app.
- **API/web**: além do novo `GET /api/projects/{id}`, nenhum outro endpoint ou contrato muda; nenhuma migration; `web-leptos` permanece intacto.
- **Config/env**: `DUX_API_BASE_URL` documentada no `.env.example` (fallback compile-time `http://localhost:4000`; emulador Android `http://10.0.2.2:4000`).
- **Build/CI/CD**: `Dockerfile` (manifests/stubs do novo membro) e `Cargo.lock` atualizados; `cargo fmt/clippy/test --workspace` passa a incluir o crate; gate de cobertura mobile ≥95% em domain+application; check de fronteira de camadas; `scripts/check-memory-rs.sh` com suporte ao pacote `mobile-dioxus`; workflow mobile nativo (Android/iOS) apenas manual/tag e sem keystores/certificados versionados.
- **Docs**: `AGENTS.md` raiz, `crates/mobile-dioxus/AGENTS.md` (novo, incluindo divergências das skills vs Dioxus 0.7/`dx`), `docs/planning/portfolio-base/backlog.md` (registro do EP-100) e specs consolidadas no archive.
- **Fora de escopo**: edição do Showcase pelo mobile, CRUD de equipes/tecnologias, administração de usuários, troca de senha no mobile, notificações/push, plugins nativos (câmera/GPS), cache offline/persistência de banco local, persistência de sessão entre reinícios do app, renderização rica de Markdown, assinatura/publicação em Play Store/App Store, CORS/desktop web, build nativo Android/iOS obrigatório no PR e demais alterações de contrato da API.
