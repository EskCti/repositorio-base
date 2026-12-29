# AGENTS.md — `crates/mobile-dioxus`

## Papel
App mobile do Portfolio Hub em **Dioxus 0.7** (iOS/Android via WebView; build desktop para
desenvolvimento), consumindo a API Axum via HTTP (`reqwest`) — nunca chama o domínio in-process
(DEC-015). Cobre Login/Perfil, Home/Dashboard, Projetos (lista/detalhe/formulário) e Showcase
público (galeria/detalhe).

## Estado atual (EP-100)
- Clean Architecture por BC: `features/{identity,catalog,showcase}/{domain,application,infrastructure,presentation}`;
  `navigation/`, `shared/`, `services/`, `widgets/`, `assets/style.css`.
- `services/api_client.rs`: `ApiClient` tipado com base URL injetável/`DUX_API_BASE_URL`
  (`option_env!`, fallback `http://localhost:4000`), Bearer via `TokenProvider`,
  `ApiError::{Network,Timeout,Parse,Unauthorized(Vec<String>),External(Vec<String>)}` (RN-008),
  retry com backoff apenas em GET `5xx`/timeout (máx. 2), sem retry `4xx`, `204` sem corpo e
  invalidação de sessão apenas em `401` autenticado.
- `services/registry.rs`: composition root `AppServices` (adapters/use cases + `SessionManager`).
- Identity: `SessionManager`/`SessionState` + `SessionStoragePort` (in-memory no EP-100),
  `LoginUseCase`/`LogoutUseCase`/`LoadProfileUseCase`/`UpdateProfileUseCase`, `AuthStore` reativo
  (wrapper de signals + `use_auth_store`), `LoginScreen`/`ProfileScreen`.
- Catalog: `HealthGateway`/`ProjectGateway`, `GetHealthDashboardUseCase`,
  `ListProjectsUseCase`, `LoadProjectUseCase`, `SaveProjectUseCase` (create/update, datas
  vazias→`null`, `description` preservada, `status` só se alterado, `Archived` somente leitura),
  `ProjectDraft` (nome/owner obrigatórios; período opcional `start <= end`), telas Home/lista/
  detalhe/formulário.
- Showcase: `IdeaNumber` (1..=24 após EP-106), `ListShowcaseUseCase`/`GetShowcaseEntryUseCase` com
  `TtlCache` apenas para leitura pública, filtros normalizados (`Mvp`..`R4`, `Planned/InProgress/Done`),
  `track` opcional em `ShowcaseCard`/`ShowcaseEntry` (exibido no detalhe), galeria com `per_page=24`
  e telas galeria/detalhe (README texto + link demo). O E2E cobre detalhe `21..24`, `25` inválido e
  `track` no payload.
- Navegação: `Route` tipada (`dioxus-router`), `/projects/new` antes de `:id`, guards
  `PrivateRoute`/`PublicOnlyRoute` reativos ao `AuthStore`, `AppShell` com `BottomNav`
  (Portfólio/Showcase/Perfil); Showcase público e Login acessíveis sem sessão.
- Testes: 67 unitários em `src` (domínio/aplicação/services/guards), 12 render tests
  (`dioxus-ssr` + `VirtualDom`) em `tests/render_screens.rs` + 8 E2E de contrato em
  `tests/e2e_flows.rs` (stub Axum em porta efêmera, sem Postgres/device).

## Stack e versões
Rust 2021 · Dioxus 0.7.10 (`dioxus` default-features=false + feature `lib`; `dioxus-router` 0.7;
`dioxus-ssr` 0.7 dev) · reqwest 0.12 (json + rustls-tls) · tokio · shared-kernel · async-trait ·
serde/serde_json · chrono · thiserror · rand · axum/tower/http-body-util (dev/E2E) ·
CLI `dx` 0.7.x (workflow nativo manual/tag).

## Features de build
- `default = []` — núcleo multiplataforma (`dioxus/lib` + router), sem renderer; usado no host/CI
  Linux (sem GTK/WebKit/SDK móvel).
- `desktop = ["dioxus/desktop", "dioxus/launch"]` e `mobile = ["dioxus/mobile", "dioxus/launch"]`
  — habilitam renderer Dioxus (WebView) e `launch`. `mobile` depende de `dioxus-desktop`, não de
  `dioxus/native`.
- `main.rs` só chama `dioxus::launch(App)` sob `desktop`/`mobile`; sem renderer há `main` de
  fallback para compilar o binário no host.

## Layout
```
src/
├── main.rs      # entrypoint nativo (launch sob feature de renderer)
├── lib.rs       # módulos públicos (app/features/navigation/services/shared/widgets)
├── app.rs       # App raiz: providers AppServices/AuthStore + Router::<Route>
├── features/
│   ├── identity/    # domain/application/infrastructure/presentation
│   ├── catalog/     # domain/application/infrastructure/presentation
│   └── showcase/    # domain/application/infrastructure/presentation
├── navigation/  # routes (Routable), guards (PrivateRoute/PublicOnlyRoute), shell (AppShell)
├── services/    # api_client, registry (AppServices)
├── shared/      # auth_store (use_auth_store/AuthStore), errors (RN-008)
└── widgets/     # ErrorList, LoadingState, EmptyState, GuardNotice, BottomNav
assets/style.css # CSS estático (exceção documentada ao Tailwind do web)
tests/render_screens.rs # render tests SSR (telas/widgets/guards)
tests/e2e_flows.rs    # E2E de contrato contra stub Axum
```

## Comandos
```bash
# Host (sem toolchain móvel)
cargo test -p mobile-dioxus
cargo test -p mobile-dioxus --test render_screens
cargo test -p mobile-dioxus --test e2e_flows
cargo clippy -p mobile-dioxus --all-targets -- -D warnings
cargo llvm-cov -p mobile-dioxus --lib --summary-only --fail-under-lines 95 \
  --ignore-filename-regex '(infrastructure|presentation|services|navigation|widgets|shared|app\.rs|main\.rs)'
bash scripts/check-mobile-boundaries.sh

# Builds nativos (workflow mobile-native.yml; manual/tag)
cargo install dioxus-cli --version 0.7.10 --locked
(cd crates/mobile-dioxus && dx build --platform android --features mobile)
(cd crates/mobile-dioxus && dx build --platform ios --features mobile)
```

## Configuração e comportamento
- `DUX_API_BASE_URL`: lida em compile-time via `option_env!` (não é lida de `.env`
  automaticamente); fallback `http://localhost:4000`; emulador Android `http://10.0.2.2:4000`.
  `ApiClient::new(base_url, ...)` permite override em testes/E2E.
- Sessão em memória (não persiste entre reinícios); `AuthStore` não expõe token às telas;
  `401` autenticado limpa sessão e guards redirecionam para `/login`; login inválido (`401`)
  exibe `errors` sem invalidar sessão; logout chama `POST /api/auth/logout` best-effort e
  aceita `204` sem corpo.
- Showcase é público (métodos `get_public*`, sem `Authorization` mesmo com sessão ativa).
- Erros da API `{ "errors": [...] }` sempre viram `DomainErrors` e são exibidos completos
  (`ErrorList`), nunca só o primeiro.

## Overrides das skills (importante)
- `config-mobile-dioxus-rs`/`references/mobile-bootstrap-pattern.md`: falam em Dioxus 0.6 e
  `cargo-mobile`. **Aqui usamos Dioxus 0.7.10 e CLI `dx` 0.7.x** (`dx build --platform ...`),
  sem `android/`/`ios/` gerados por `cargo-mobile`.
- `test-dioxus-unit-rs`/`test-dioxus-e2e-rs`: citam `dioxus-testing` (inexistente no crates.io
  0.7) e device/Postgres. **Aqui**: render tests com `dioxus-ssr` + `VirtualDom`, E2E de
  contrato com stub Axum local em porta efêmera; guards em unit/render (não no E2E de contrato).
- `config-dioxus-cicd-rs`: cita `cargo mobile`; **aqui** o workflow `mobile-native.yml` usa
  `dx build --platform android|ios --features mobile`, apenas manual/tag, sem keystores.
- Estilo: CSS estático em `assets/style.css` (sem pipeline Tailwind/Node no crate mobile).

## Limites
- `domain`/`application` **não** importam `dioxus`, `reqwest` nem APIs de plataforma
  (verificado por `scripts/check-mobile-boundaries.sh` no CI).
- Regras de negócio pesadas (RBAC, transições, unicidade) permanecem no backend; o app valida
  apenas invariantes de apresentação.
- Telas não instanciam adapters HTTP; recebem use cases via contexto (`AppServices`).
- Fora do EP-100: edição de Showcase, CRUD de equipes/tecnologias, admin de usuários, troca de
  senha mobile, push/plugins nativos, cache offline, persistência de sessão, Markdown rico,
  assinatura/publicação em stores, CORS/desktop web.

## Skills aplicáveis
`config-mobile-dioxus-rs` (com overrides acima), `backend-dioxus-api-client-rs`, `core-dioxus-*`,
`test-dioxus-unit-rs`, `test-dioxus-e2e-rs`, `config-dioxus-cicd-rs`, `config-cicd-rs`,
`config-docker-rs`, `config-agents-md`.

> **Nota de memory-check:** os render tests ficam em `tests/render_screens.rs` (integração) porque o runtime SSR do Dioxus retém alocações globais no processo de teste; o LeakSanitizer (`--lib`) cobre domínio/aplicação/services/guards sem esses falsos positivos de framework.
