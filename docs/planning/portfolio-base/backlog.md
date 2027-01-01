# Backlog — Portfolio Hub (MVP)

**Baseado em**: `docs/discovery/portfolio-base/requirements.md` (RF-001..RF-014, RN-001..RN-009) + `docs/discovery/ml-pricer/requirements.md` (RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025) + `docs/modeling/portfolio-base/*`
**Análise DDD**: `ddd-strategic-model.md` + `ddd-tactical-model.md` + `ddd-operational-notes.md`
**Data**: 2026-12-11 (MVP) · 2026-12-30 (complemento EP-107) · 2027-01-01 (planejamento EP-109)
**Total**: **5 épicos** (3 Bounded Contexts + 2 técnicos) · **24 stories** · **152 tasks** (MVP)
**Complemento (EP-107)**: **1 épico** (BC-04 `ml-pricing`) · **6 stories** (US-050..US-055) · **34 tasks**
**Complemento (EP-108)**: **1 épico** (R1 — Showcase imersivo) · **4 stories** (US-060..US-063) · **27 tasks** ✅ implementado (`ep-108-showcase-immersive`, 2027-01-01)
**Próximo passo (EP-109)**: **1 épico** (R1 — Design profissional do mobile) · **2 stories** (US-064..US-065) · **8 tasks** — planejado (2027-01-01)
**Perfil de entrega**: `docs/planning/portfolio-base/delivery-profile.md`
**Stack**: **Rust (Axum + sqlx + Postgres) · Leptos SSR (web admin) · Dioxus (mobile — release futura)** — **fixa**
**Modo**: `layer-tasks` (inside-out, cada task com **Agent** `display_name` + **Prompt**)
**Releases**: R0 = Bootstrap · R1 = MVP · R2 = R1 (Mobile + módulos de vitrine)

> Ver `stories.md` (GWT) · `prioritization.md` (MoSCoW/ROI) · `traceability.md` (cobertura) · `dor.md` (DoR T11).
> Todas as 24 stories estão **PRONTAS** (DoR). Nenhuma linha "template full-stack": cada task é específica.

---

## Roadmap

### Release 0 — Bootstrap (EP-000, 21 pts)
- **EP-000 [TECH]**: Bootstrap e Infraestrutura.

### Release 1 — MVP (EP-001..EP-004, 103 pts)
- **EP-001**: Identity (BC-03, Generic) — 29 pts.
- **EP-002**: Catalog (BC-01, Core) — 45 pts.
- **EP-003**: Showcase (BC-02, Supporting) — 21 pts.
- **EP-004 [TECH]**: Enablers (OpenAPI + Observability) — 8 pts.

### Complemento — MVP nº 1 (EP-107, 50 pts)
- **EP-107 [MVP]**: Precificador/Auditor Mercado Livre (BC-04 `ml-pricing`, Core) — 6 stories (US-050..US-055) — ✅ implementado (`ep-107-ml-pricer`, 2026-12-31).

### Complemento — R1 (EP-108, Showcase imersivo)
- **EP-108 [Showcase/R1]**: Showcase imersivo — mídias, modal e hover preview — 4 stories (US-060..US-063) — ✅ implementado (`ep-108-showcase-immersive`, 2027-01-01).

### Próximo passo — R1 (EP-109, Design mobile)
- **EP-109 [Mobile/R1]**: Design profissional do app mobile (design system, componentes, telas e validação visual) — 2 stories (US-064..US-065) — planejado (ver §EP-109).

### Release 2 — R1 (fora do MVP — Won't)
- **EP-100 [TECH/funcional]**: Mobile Dioxus (Login, Perfil, Projects, Showcase) — ✅ implementado (ver §EP-100).
- **Módulos de vitrine R1**: Gateway, Bulk Process, Feature Flags, PDF, Observability avançada.
- **EP-106 [Showcase/complemento]**: Trilha Modernização Protheus no Showcase (24 entradas + `/protheus` + prova viva idempotente/fiscal no mock) — ✅ implementado (ver §EP-106; plano em `docs/planning/plano-complemento-portfolio-hub.md`).

> Total MVP: 21 + 103 = **124 story points**.

---

## Decisão sobre Enablers (OpenAPI / Observability)

**Decisão:** OpenAPI é tratado em **duas camadas** — (a) anotações `utoipa` **por BC** (tasks `interface:docs` com Agent `API Docs (Rust / utoipa)` dentro de EP-001/002/003); (b) **aggregator `/docs`** e observability (`/health`, `/metrics`, OTel) no **épico técnico EP-004**.

**Justificativa:** os DTOs/handlers pertencem aos BCs (coesão), mas o *endpoint agregador* e a *telemetria transversal* não têm dono de domínio — agrupá-los em EP-004 torna RF-012/RF-013 explícitos e testáveis sem inflar o Core. Alinha DEC-004 (enablers, não BCs).

---

## EP-000 [TECH]: Bootstrap e Infraestrutura

**Descrição**: Workspace Cargo, shared-kernel, `api` Axum, `web-leptos`, docker-compose dev (Postgres + Redis + mock-protheus), Docker de produção, CI/CD, SQLx migrations, AGENTS.md.
**BC/SD**: técnico (não é BC)
**Tamanho**: M
**Dependências**: Nenhuma
**Release**: 0
**OpenSpec**: `bootstrap-portfolio-base`
**Status (2026-12-11)**: ✅ **Implementado na Fase 3** — workspace + 4 crates, `/health`=200 com Postgres, `cargo leptos build` (SSR+wasm) verde, fmt/clippy/test/coverage (98,25%) e memory-check verdes localmente. Build das imagens Docker fica a cargo do job `build-images` do CI (não executado localmente para não puxar `rust:1-bookworm`).

### US-000: Scaffold do workspace + `/health`
> Como desenvolvedor, quero o workspace Cargo e `/health`, para que a base suba.
**Bloqueada por**: Nenhuma (pode começar)

- [ ] `infra:fullstack` Orquestrar setup full-stack Rust (~2h)
  - **Agent:** `Config Full-Stack Rust`
  - **Prompt:** "Configure o workspace Cargo do Portfolio Hub: members `shared-kernel`, `api` (Axum :4000), `web-leptos` (SSR :3000). Use OpenSpec (change `bootstrap-portfolio-base`). Não crie módulos de BC ainda."
- [ ] `infra:setup` Bootstrap backend Axum (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "Crie `crates/api` com Axum, AppState (PgPool placeholder), roteador raiz e estrutura `modules/` vazia. Target de build `cargo build` verde."
- [ ] `infra:setup` Bootstrap web Leptos SSR (~2h)
  - **Agent:** `Config Project (Leptos)`
  - **Prompt:** "Crie `crates/web-leptos` com Leptos SSR + Tailwind v4, rota raiz renderizando layout vazio, apontando para a API em `http://localhost:4000`."
- [ ] `infra:shell-web` Shell admin (sidebar/topbar/rodapé) (~2h)
  - **Agent:** `Config Shared Web (Leptos)`
  - **Prompt:** "Configure o shell admin: sidebar colapsável com Dashboard/Projetos/Equipes/Tecnologias/Showcase, topbar e rodapé. Rotas privadas ainda sem guard (guard entra em US-014)."
- [ ] `interface:controller` Endpoint `GET /health` (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie handler `GET /health` em `crates/api` retornando 200 com `{status:'ok'}` e latência mínima. Sem acesso a banco."

### US-001: Shared Kernel
> Como desenvolvedor, quero o kernel compartilhado, para que os BCs acumulem erros e sigam a mesma fundação.
**Bloqueada por**: US-000

- [ ] `domain:shared` Criar shared-kernel (~2h)
  - **Agent:** `Config Shared Core (Rust)`
  - **Prompt:** "Crie `crates/shared-kernel` com `DomainResult<T> = std::result::Result<T, DomainErrors>`, `DomainErrors` (Vec de erros, acumula todos), trait `Entity`, trait `ValueObject`, trait `UseCase`. **Não** redefina `Result`. Sem dependência de infra."
- [ ] `test:unit` Testes do shared-kernel (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `DomainErrors` acumulando múltiplos erros (RN-008) e os traits base. 100% de cobertura do crate."

### US-002: Docker dev/prod + mock Protheus
> Como desenvolvedor, quero `docker compose up` + mock, para onboarding reprodutível.
**Bloqueada por**: US-000

- [ ] `infra:setup` Criar `crates/mock-protheus` (~2h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie o crate `crates/mock-protheus` (Axum :4001) isolado do workspace de domínio, expondo `/mock/protheus/pedidos` e `/mock/protheus/clientes` com dados simulados (sem credenciais)."
- [ ] `interface:controller` Endpoints do mock Protheus (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Implemente `GET /mock/protheus/pedidos` e `GET /mock/protheus/clientes` retornando JSON estático realista (RF-014)."
- [ ] `infra:docker` Dockerfiles + docker-compose dev/prod (~3h)
  - **Agent:** `Config Docker (Rust)`
  - **Prompt:** "Crie Dockerfile multi-stage para `api` e `web-leptos` (build + runtime enxuto, multi-arch amd64/arm64) e `docker-compose.yml` dev com Postgres + Redis + mock-protheus. Nenhum segredo no arquivo (RNF-006/012/014)."
- [ ] `test:unit` Testes do mock (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste os handlers do mock Protheus retornando 200 e shape esperado."

### US-003: CI/CD GitHub Actions
> Como dono, quero pipeline de qualidade, para PR verde e deploy reprodutível.
**Bloqueada por**: US-000, US-001

- [ ] `infra:cicd` Pipeline CI/CD (fmt, clippy, test, coverage, build, memory) (~3h)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Crie `.github/workflows/ci.yml`: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo llvm-cov` (gate ≥95% domain+app), build Docker em main, job `memory-check` (schedule) e `gitleaks` (RNF-006/009/010/015)."

### US-004: SQLx + migrations + AGENTS.md
> Como desenvolvedor, quero Postgres via sqlx e documentação de agentes, para schema por módulo.
**Bloqueada por**: US-000, US-002

- [ ] `infra:migration` Configurar SQLx + migrations por módulo (~2h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Configure `sqlx` com `DATABASE_URL`, pasta `migrations/` por módulo e `sqlx::migrate!` no boot. Defina ownership de schema por BC (sem cross-BC join). Decida sqlx puro vs sqlx-cli no CI (PEND-006)."
- [ ] `infra:db` `AppState` com `PgPool` (~2h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Adicione `PgPool` ao `AppState` (container de deps compartilhado, não `Arc<dyn Repo>` por módulo) e injeção via `State` nos handlers."
- [ ] `infra:docs-agents` Gerar AGENTS.md raiz + por crate (~1h)
  - **Agent:** `Config AGENTS.md`
  - **Prompt:** "Crie `AGENTS.md` na raiz e em `crates/{shared-kernel,api,web-leptos,mock-protheus}` com stack, comandos (build/test/fmt/clippy), camadas e skills aplicáveis."

### Fechamento EP-000
- [ ] `test:coverage` Cobertura ≥95% domain+app do bootstrap (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Rode `cargo llvm-cov` e garanta ≥95% lines em domain+application do shared-kernel/health."
- [ ] `quality:ci-verify` Pipeline verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Abra PR de bootstrap; corrija fmt/clippy/test/coverage até CI verde."
- [ ] `quality:memory-leak` Memory-check do bootstrap (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode `config-cicd-rs/scripts/check-memory-rs.sh`; confirme job `memory-check` sem findings críticos (RNF-015)."

**Gate EP-000**: `cargo test -p shared-kernel` + `GET /health` = 200 + CI inicial verde.

---

## EP-001: Identity (BC-03, Generic)

**Bounded Context**: BC-03 Identity
**Descrição**: Usuários, roles, hash de senha, JWT e RBAC.
**Tamanho**: M
**Dependências**: EP-000
**Release**: 1
**Módulo**: `crates/api/src/modules/identity`
**OpenSpec**: `ep-001-identity`
**Status (2026-12-11)**: ✅ **Implementado (backend + web)** — `crates/api/src/modules/identity` e
`crates/web-leptos/src/features/identity`. Gate local: fmt/clippy/test verdes (75 unit backend + 24 unit web + E2E real com Postgres),
cobertura Identity domain+application **≥95%**, `cargo leptos build` (SSR+wasm) verde e smoke
`/login`=200 / register=201 / login=200. Desvios do MVP: logout stateless (sem denylist) e token em
`localStorage`; gate de cobertura exclui `identity/(infrastructure|interfaces)` (cobertos por E2E).
**Nota**: Não há `config-auth-rs` → construir com `core-*-rs` + `backend-controller-rs` (DEC-003).

### US-010: Registro de usuário com hash
> Como operador, quero registrar usuários com senha em hash, para acesso seguro.
**Bloqueada por**: US-001, US-004

- [ ] `domain:vo` VOs de Identity (~2h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie VOs `UserId`, `UserName` (2..100), `Email` (trim+lowercase+formato), `RawPassword` (mín. 8, nunca persistido), `PasswordHash`, `Role` (Admin/Member), `UserStatus`. `Create()` → `DomainResult` acumulando erros (RN-007/RN-009)."
- [ ] `domain:entity` Aggregate `User` (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie `User` (id, name, email, password_hash, role, status, created_at) com `register`, `change_password`, `assign_role`, `deactivate`/`activate`. Nunca armazena `RawPassword` (RN-007)."
- [ ] `domain:repository` Porta `UserRepository` (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina trait `UserRepository`: `save`, `find_by_id`, `find_by_email`, `exists_by_email`, `delete` (assíncrono)."
- [ ] `domain:service` Portas `PasswordHasher`/`TokenIssuer` + `RbacPolicy` (~2h)
  - **Agent:** `Core Domain Service (Rust)`
  - **Prompt:** "Defina traits `PasswordHasher::hash/verify`, `TokenIssuer::issue/validate` e o service puro `RbacPolicy::can(role, action)` (RN-006). Sem crate de cripto no domínio."
- [ ] `app:dto` DTOs de Identity (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `RegisterInDTO`, `AuthTokenOutDTO`, `UserOutDTO` com serde + `ToSchema` (utoipa)."
- [ ] `app:usecase` `RegisterUserUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `RegisterUserUseCase` que valida via VOs, verifica e-mail único (`exists_by_email`), hasheia via `PasswordHasher` e persiste. Retorna lista completa de `DomainErrors` (RN-007/008/009)."
- [ ] `infra:persistence` `UserSqlxRepository` (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `UserSqlxRepository` com sqlx (PgPool). Mapeie row↔`User`; persista apenas `password_hash`. Trate erro de unicidade de e-mail."
- [ ] `infra:migration` Tabela `users` (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migration `users` (id uuid pk, name, email unique, password_hash, role, status, created_at)."
- [ ] `interface:controller` `POST /api/users` (registro) (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie handler `POST /api/users` (ou `/api/auth/register`) chamando `RegisterUserUseCase`; 201 no sucesso, 400 com `{errors:[...]}` na falha."
- [ ] `interface:docs` Anotações utoipa de Identity (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs (`ToSchema`) e handlers (`#[utoipa::path]`) de Identity; schemas de Register/Token/User."
- [ ] `test:unit` Testes de VOs/entity/use case (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste VOs, `User::register`, `RegisterUserUseCase` (email duplicado, senha fraca) e acumulação de erros (RN-007/008/009)."

### US-011: Login + JWT
> Como operador, quero autenticar e receber JWT, para acessar rotas protegidas.
**Bloqueada por**: US-010

- [ ] `app:usecase` `LoginUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `LoginUseCase` que busca por e-mail, verifica hash via `PasswordHasher::verify` e emite JWT via `TokenIssuer::issue` (claims `sub`,`role`,`exp`). Retorna 401 genérico em falha."
- [ ] `infra:adapter` Adapters Argon2Hasher + JwtTokenIssuer + AuthGuard (~3h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Implemente `PasswordHasher` com Argon2, `TokenIssuer` com JWT (HS256, secret via env) e middleware `tower` `AuthGuard` que valida o token e injeta `Claims`. Registre no `AppState`."
- [ ] `interface:controller` `POST /api/auth/login` + guard (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `POST /api/auth/login` retornando `AuthTokenOutDTO`; aplique `AuthGuard` às rotas privadas; 401 sem token inválido (RNF-004)."
- [ ] `interface:docs` Documentar claims JWT (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Documente o esquema de segurança Bearer e claims `sub/role/exp` (DEC-010) no OpenAPI."
- [ ] `test:unit` Teste `LoginUseCase` (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste login sucesso/falha; verifique emissão de claims e nunca persistir senha pura."
- [ ] `test:e2e` Login 200/401 (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: register → login 200 com token; login com senha errada → 401; rota protegida sem Bearer → 401 (RNF-004)."

### US-012: RBAC — admin gerencia usuários/roles
> Como admin, quero listar/alterar usuários, para governar o acesso.
**Bloqueada por**: US-011

- [ ] `domain:service` Finalizar `RbacPolicy` (~1h)
  - **Agent:** `Core Domain Service (Rust)`
  - **Prompt:** "Implemente `RbacPolicy::can(role, action)` com matriz admin/member (RN-006, DEC-008). Puro, sem I/O."
- [ ] `app:usecase` `CreateUserUseCase` + `AssignRoleUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie use cases admin-only: criação de usuário e troca de role. Verifique `RbacPolicy::can` antes de executar (403 se não autorizado)."
- [ ] `app:query` `ListUsersQuery` (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie `ListUsersQuery` paginado retornando `UserSummary` (id, name, email, role, status)."
- [ ] `interface:controller` `GET /api/users` + `PUT /api/users/{id}/role` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET /api/users` (admin) e `PUT /api/users/{id}/role`; 403 para `member` (RN-006)."
- [ ] `test:unit` Teste `RbacPolicy` (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste a matriz de permissões admin/member (RN-006)."
- [ ] `test:e2e` 403 para member (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: admin cria/atualiza usuário (200); member recebe 403 em `/api/users` e `/role`."

### US-013: Perfil + troca de senha
> Como usuário, quero ver/editar perfil e trocar senha, para manter meus dados.
**Bloqueada por**: US-010

- [ ] `app:usecase` `ChangePasswordUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `ChangePasswordUseCase` validando a senha atual via `PasswordHasher::verify` e re-hasheando a nova (RN-007). Retorne lista de erros."
- [ ] `app:query` `GetProfileQuery` (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie `GetProfileQuery` retornando `UserOutDTO` do usuário autenticado (`sub`)."
- [ ] `interface:controller` `GET/PUT /api/me` + `PUT /api/me/password` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie endpoints de perfil autenticados; `PUT /api/me/password` com senha atual + nova (RNF-004)."
- [ ] `interface:docs` Anotações utoipa de perfil (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Documente `/api/me` e `/api/me/password` no OpenAPI."
- [ ] `test:unit` Teste troca de senha (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `ChangePasswordUseCase` (senha atual correta/incorreta, nova fraca) e `GetProfileQuery`."
- [ ] `test:e2e` Perfil/senha (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: login → GET /api/me → PUT /api/me → PUT /api/me/password; verifique 200 e erros 400."

### US-014: Web admin de autenticação
> Como operador/admin, quero telas de auth no Leptos, para sessão/guards/RBAC.
**Bloqueada por**: US-011

- [ ] `interface:entity` Entidades UI de Identity (~2h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie `AuthSession`, `LoginForm`, `UserSummary`, `UserForm`, `ProfileForm`, `ChangePasswordForm` como structs espelho (sem regra de negócio)."
- [ ] `interface:usecase` Use cases UI de Identity (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie `LoginUseCase`, `LogoutUseCase`, `ListUsersUseCase`, `CreateUserUseCase`, `AssignRoleUseCase`, `LoadProfileUseCase`, `UpdateProfileUseCase`, `ChangePasswordUseCase` chamando repositórios HTTP."
- [ ] `interface:repository` Repositórios HTTP de Identity (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Crie `IAuthApi`, `IUserApi`, `IProfileApi` com reqwest/server fns contra a API Axum; preserve `{errors:[...]}` (RN-008). Token em `AuthSession`."
- [ ] `interface:page` Páginas de auth (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie `/login`, `/logout`, `/users`, `/users/new`, `/users/{id}/role`, `/profile`, `/profile/password`. Guards: sem token → `/login`; `/users*` só admin."
- [ ] `interface:form-web` Formulários de auth (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Formulários de login, criação de usuário, troca de role, perfil e senha; exiba a lista completa de erros do backend."
- [ ] `test:unit-web` Testes dos use cases UI (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste `LoginUseCase`, `ListUsersUseCase`, `ChangePasswordUseCase` com repositórios mockados (sucesso + erro)."

### Fechamento EP-001
- [ ] `test:coverage` Cobertura ≥95% Identity (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Garanta ≥95% lines em domain+application do módulo identity."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "PR de identity: fmt/clippy/test/coverage/E2E verdes."
- [ ] `quality:memory-leak` Memory-check Identity (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode check-memory-rs; sem findings críticos (Arc/JWT/DB pool)."

---

## EP-002: Catalog (BC-01, Core)

**Bounded Context**: BC-01 Catalog
**Descrição**: Project, Team, Member, Technology, vínculos N:N, listagem/filtro, dashboard de saúde.
**Tamanho**: G
**Dependências**: EP-000, EP-001 (owner válido via Identity)
**Release**: 1
**Módulo**: `crates/api/src/modules/catalog`
**OpenSpec**: `ep-002-catalog`

**Status (2026-12-13)**: ✅ **Implementado (backend + web)** — US-020..US-027 concluídas; OpenSpec `ep-002-catalog` 51/51 (validate --strict OK); cobertura domain+application no gate de CI 97,56%; memory-check (LeakSanitizer) PASS. Próximo: EP-003 Showcase.

### US-020: VOs do Catalog
> Como desenvolvedor, quero os VOs do Catalog, para validar entradas antes de persistir.
**Bloqueada por**: US-001, US-004

- [ ] `domain:vo` VOs de Project (~2h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie `ProjectId`, `ProjectName` (2..120), `ProjectDescription` (≤2000), `Period` (RN-003: start≤end), `ProjectStatus` (Planned/InProgress/Completed/Cancelled/Archived), `OwnerId` (não vazio)."
- [ ] `domain:vo` VOs de Team/Member/Technology (~2h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie `TeamId/TeamName`, `MemberId/MemberName/MemberEmail/MemberRole`, `TechId/TechTag` (trim+lowercase+colapsa, 1..40 — RN-005), `TechCategory`. Acumule erros (RN-008/009)."
- [ ] `test:unit` Testes dos VOs (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `Period` (RN-003), `TechTag` normalização/dedupe (RN-005) e acumulação de erros (RN-008/009)."

### US-021: Aggregate Project + owner válido
> Como equipe, quero cadastrar/editar/arquivar projetos, para o portfólio refletir o ciclo de vida.
**Bloqueada por**: US-020, US-010

- [ ] `domain:entity` Aggregate `Project` (~3h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie `Project` com `create/rename/change_description/change_status/archive/assign_owner/link_*/unlink_*/is_archived`. `archive()` só se `Completed|Cancelled` (RN-001); `change_status` valida transição só para frente (DEC-011). `team_ids`/`tech_ids` como Set."
- [ ] `domain:repository` Porta `ProjectRepository` (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina trait `ProjectRepository`: `save`, `find_by_id`, `delete`, `exists`."
- [ ] `app:dto` DTOs de Project (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `ProjectInDTO`, `ProjectOutDTO` com serde + `ToSchema`."
- [ ] `app:usecase` `CreateProjectUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `CreateProjectUseCase`: valida VOs, valida `owner_id` via `UserDirectoryPort::user_exists` (RN-002/DEC-013), cria `Project` e persiste. Falha com lista completa de erros."
- [ ] `app:usecase` `UpdateProjectUseCase` + `ArchiveProjectUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Edite nome/descrição/período/status e implemente `ArchiveProjectUseCase` chamando `Project::archive()` (RN-001) e publicando `ProjectArchived` (bus in-process)."
- [ ] `infra:persistence` `ProjectSqlxRepository` (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `ProjectSqlxRepository` com sqlx; mapeie row↔`Project`, incluindo Sets de team/tech ids."
- [ ] `infra:adapter` `UserDirectoryPort` no módulo identity (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `UserDirectoryPort::user_exists`/`get_summary` no módulo identity consultando `users` (sem expor entidade cross-BC)."
- [ ] `infra:migration` Tabelas de Project + vínculos (~2h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migrations `projects`, `project_teams`, `project_techs` (FKs lógicas por id, unique pair)."
- [ ] `interface:controller` `/api/projects` + archive (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `POST /api/projects`, `PUT /api/projects/{id}`, `POST /api/projects/{id}/archive`; 201/200 e `{errors:[...]}` em erro."
- [ ] `interface:docs` Anotações utoipa de Project (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs e handlers de Project no OpenAPI."
- [ ] `test:unit` Testes Project + use cases (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `archive()` (RN-001), transições (DEC-011), owner inválido (RN-002/DEC-013) e `Period` (RN-003)."
- [ ] `test:e2e` CRUD/arquivar Project (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar projeto (owner válido) → editar → arquivar (só se Completed/Cancelled) → 400 com erros."

### US-022: Team + Member
> Como equipe, quero equipes e membros únicos por e-mail, para organizar as pessoas.
**Bloqueada por**: US-020

- [ ] `domain:entity` Aggregate `Team` + `Member` (~3h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie `Team` (id, name, members) com `add_member` (dedupe por `MemberEmail` normalizado — RN-004/DEC-012), `remove_member`, `change_member_role`. `Member` é entity interna."
- [ ] `domain:repository` Porta `TeamRepository` (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina trait `TeamRepository`: `save`, `find_by_id`, `delete`, `exists`."
- [ ] `app:dto` DTOs de Team/Member (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `TeamInDTO`, `TeamOutDTO`, `MemberInDTO`."
- [ ] `app:usecase` `CreateTeamUseCase` + `AddMemberUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie use cases de equipe e membros; aplique RN-004/DEC-012 e retorne lista de erros."
- [ ] `infra:persistence` `TeamSqlxRepository` (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `TeamSqlxRepository` (Team + Members), mapeando `toDomain/fromDomain`."
- [ ] `infra:migration` Tabelas `teams`/`members` (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migrations `teams` e `members` (member pertence a team; unique (team_id, email))."
- [ ] `interface:controller` `/api/teams` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET/POST/PUT /api/teams` usando os use cases; erros como `{errors:[...]}`."
- [ ] `interface:docs` Anotações utoipa de Team (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs e handlers de Team/Member."
- [ ] `test:unit` Teste `add_member` (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste dedupe por e-mail na equipe (RN-004/DEC-012) e mesma pessoa em equipes diferentes (permitido)."
- [ ] `test:e2e` Equipes/membros (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar equipe → adicionar 2 membros (mesmo e-mail → erro) → editar papel."

### US-023: Technology (catálogo global)
> Como equipe, quero um catálogo global de tecnologias normalizadas.
**Bloqueada por**: US-020

- [ ] `domain:entity` Aggregate `Technology` (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie `Technology` (id, tag: TechTag, category) com `create/rename/change_category`; tag sempre normalizada (RN-005)."
- [ ] `domain:repository` Porta `TechnologyRepository` (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina trait com `save`, `find_by_id`, `find_by_tag`, `delete`."
- [ ] `app:dto` DTOs de Technology (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `TechnologyInDTO`, `TechnologyOutDTO`."
- [ ] `app:usecase` `CreateTechnologyUseCase` (~1h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `CreateTechnologyUseCase` normalizando a tag e rejeitando duplicata global (RN-005/DEC-016)."
- [ ] `infra:persistence` `TechnologySqlxRepository` (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente repositório sqlx e trate violação de unicidade de `tag`."
- [ ] `infra:migration` `technologies` com unique tag (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migration `technologies` (id, tag unique, category) — unicidade global (DEC-016)."
- [ ] `interface:controller` `/api/technologies` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET/POST /api/technologies`; 201/200 e `{errors:[...]}`."
- [ ] `interface:docs` Anotações utoipa de Technology (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs/handlers de Technology."
- [ ] `test:unit` Teste `TechTag`/unicidade (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste normalização (RN-005) e rejeição de duplicata global (DEC-016)."
- [ ] `test:e2e` Technologies (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar tech → duplicata (case/space) → 400."

### US-024: Vínculos N:N
> Como equipe, quero vincular equipes/tecnologias ao projeto, de forma idempotente.
**Bloqueada por**: US-021, US-022, US-023

- [ ] `app:usecase` Link/Unlink Projeto↔Equipe/Tecnologia (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `LinkProjectTeamUseCase`, `UnlinkProjectTeamUseCase`, `LinkProjectTechnologyUseCase`, `UnlinkProjectTechnologyUseCase`; vínculos idempotentes via métodos `link_*`/`unlink_*` do `Project`."
- [ ] `interface:controller` Endpoints de vínculo (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `POST/DELETE /api/projects/{id}/teams` e `POST/DELETE /api/projects/{id}/techs`; 204 no delete."
- [ ] `test:unit` Teste de idempotência (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste que vincular duas vezes não duplica e desvincular remove."
- [ ] `test:e2e` Vínculos (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar projeto+equipe+tech → vincular → consultar → desvincular."

### US-025: Listagem/filtro/paginação
> Como equipe, quero listar/filtrar/paginar projetos.
**Bloqueada por**: US-021

- [ ] `app:query` `ListProjectsQuery` + `ProjectFilter` (~2h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie `ListProjectsQuery` com filtros status/team/tech, `Page<T>` e ordenação estável (RF-007)."
- [ ] `infra:persistence` Query SQL de listagem (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente a leitura paginada com SQL (LIMIT/OFFSET, ORDER BY estável). Otimize para p95 < 200ms (RNF-001)."
- [ ] `interface:controller` `GET /api/projects` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET /api/projects?status=&team=&tech=&page=` retornando `Page<ProjectSummary>`."
- [ ] `test:unit` Teste da query (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste montagem de filtros e paginação."
- [ ] `test:e2e` Filtro/paginação (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar N projetos → filtrar por status/equipe/tech → paginar/ordenar."

### US-026: Dashboard de saúde
> Como equipe, quero totais por status/equipe/tecnologia.
**Bloqueada por**: US-021, US-022, US-023

- [ ] `app:query` `GetHealthDashboardQuery` (`HealthQuery`) (~2h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie `HealthQuery` com `totals_by_status/by_team/by_technology` (RF-008). Default: SQL agregado."
- [ ] `domain:service` `PortfolioHealthCalculator` (opcional) (~1h)
  - **Agent:** `Core Domain Service (Rust)`
  - **Prompt:** "Opcional: cálculo puro de agregações caso a query não resolva em SQL. Se SQL bastar, deixe como `Could`."
- [ ] `infra:persistence` Agregações SQL (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente as agregações (`GROUP BY`) otimizadas (RNF-001)."
- [ ] `interface:controller` `GET /api/health-dashboard` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET /api/health-dashboard` retornando `HealthDashboard`."
- [ ] `test:unit` Teste do dashboard (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste agregação com zero e com dados."
- [ ] `test:e2e` Dashboard (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: criar dados → GET dashboard → conferir totais."

### US-027: Web admin do Catalog
> Como equipe, quero as telas do Catalog no Leptos.
**Bloqueada por**: US-021, US-022, US-023, US-025, US-026, US-014

- [ ] `interface:entity` Entidades UI do Catalog (~2h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie `ProjectSummary`, `ProjectForm`, `TeamSummary`, `TeamForm`, `TechTagItem`, `TechForm`, `HealthDashboard` (DTO espelho)."
- [ ] `interface:usecase` Use cases UI do Catalog (~3h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie `ListProjectsUseCase`, `SaveProjectUseCase`, `ArchiveProjectUseCase`, `GetHealthDashboardUseCase`, `ListTeamsUseCase`, `SaveTeamUseCase`, `ListTechnologiesUseCase`, `SaveTechnologyUseCase` (HTTP)."
- [ ] `interface:repository` Repositórios HTTP do Catalog (~3h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Crie `IProjectApi`, `IHealthApi`, `ITeamApi`, `ITechnologyApi` (reqwest/server fns), preservando `{errors:[...]}` (DEC-015/RN-008)."
- [ ] `interface:page` Páginas do Catalog (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie `/` (dashboard), `/projects`, `/projects/new`, `/projects/{id}`, `/projects/{id}/edit`, `/teams`, `/teams/new`, `/teams/{id}/edit`, `/technologies`. Botão Arquivar só para Completed/Cancelled."
- [ ] `interface:form-web` Formulários do Catalog (~3h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Formulários de projeto (com multiselect de equipes/techs), equipe/membros e tecnologia; exiba a lista completa de erros."
- [ ] `test:unit-web` Testes dos use cases UI (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste `ListProjectsUseCase`, `ArchiveProjectUseCase`, `GetHealthDashboardUseCase` com repositórios mockados."

### Fechamento EP-002
- [ ] `test:coverage` Cobertura ≥95% Catalog (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Garanta ≥95% lines em domain+application do catalog."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "PR de catalog: fmt/clippy/test/coverage/E2E verdes."
- [ ] `quality:memory-leak` Memory-check Catalog (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode check-memory-rs; sem findings críticos (Arc/Sets/DB pool)."

---

## EP-003: Showcase (BC-02, Supporting)

**Bounded Context**: BC-02 Showcase
**Descrição**: Entradas das 20 ideias (status, release, link, README), seed idempotente, leitura pública e edição.
**Tamanho**: M
**Dependências**: EP-000, EP-002 (ProjectLookupPort/`ProjectRef`)
**Release**: 1
**Módulo**: `crates/api/src/modules/showcase`
**OpenSpec**: `ep-003-showcase`
**Status (2026-12-14)**: ✅ **Implementado (backend + web)** — US-030..US-033 concluídas; OpenSpec `ep-003-showcase` 28/28; cobertura domain+application no gate de CI 97,79%; memory-check (LeakSanitizer) PASS. Próximo: EP-004 Enablers.

### US-030: Seed das 20 ideias
> Como dono, quero o dataset das 20 ideias idempotente.
**Bloqueada por**: US-004, US-001

- [ ] `domain:vo` VOs de Showcase (~2h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie `ShowcaseEntryId`, `IdeaNumber` (1..=20), `IdeaTitle` (2..120), `IdeaSummary` (≤500), `ReleaseTag` (Mvp/R1..R4), `ShowcaseStatus` (Planned/InProgress/Done), `DemoLink` (URL http(s)), `ReadmeMarkdown`, `ProjectRef` (Option<ProjectId>)."
- [ ] `domain:entity` Aggregate `ShowcaseEntry` (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie `ShowcaseEntry` com `create/update_content/change_status/link_project/publish`; `publish`→`Done` valida README + demo link (DEC-014)."
- [ ] `domain:repository` Porta `ShowcaseEntryRepository` (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina trait: `save`, `find_by_id`, `find_by_idea_number`, `delete`, `bulk_upsert_seed`."
- [ ] `app:usecase` `SeedShowcaseUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `SeedShowcaseUseCase` que lê `seed/ideas.json` (20 entradas, nº 1..20 único) e faz upsert idempotente por `idea_number`."
- [ ] `infra:persistence` `ShowcaseSqlxRepository` (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente repositório sqlx com `bulk_upsert_seed` (ON CONFLICT idea_number)."
- [ ] `infra:migration` Tabela `showcase_entries` (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migration `showcase_entries` (id, idea_number unique, title, summary, status, release, demo_link, readme_md, project_id)."
- [ ] `infra:seed` `seed/ideas.json` + seed runner (~2h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie `seed/ideas.json` com as 20 ideias (título, resumo, release) e um runner que chama `SeedShowcaseUseCase` no boot de dev."
- [ ] `test:unit` Teste do seed (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste validação do dataset (nº único, release válida) e idempotência do upsert."

### US-031: ShowcaseEntry update/publish
> Como equipe/admin, quero editar status/link/README de uma entrada.
**Bloqueada por**: US-030, US-021

- [ ] `app:dto` DTOs de Showcase (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `ShowcaseEntryInDTO`, `ShowcaseEntryOutDTO`, `ShowcaseCardDTO`."
- [ ] `app:usecase` `UpdateShowcaseEntryUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Edite status/link/README; se `status == Done`, exija README + demo link (DEC-014); valide `project_ref` via `ProjectLookupPort`."
- [ ] `infra:adapter` `ProjectLookupPort` (Catalog) (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `ProjectLookupPort::project_exists` consultando o módulo catalog (por id, sem join)."
- [ ] `interface:controller` `PUT /api/showcase/{idea}` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `PUT /api/showcase/{idea}`; 200/400 com `{errors:[...]}`."
- [ ] `interface:docs` Anotações utoipa de Showcase (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs/handlers de Showcase."
- [ ] `test:unit` Teste `publish` (DEC-014) (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `publish` sem README/link → erro; com ambos → Done; `project_ref` inválido → erro."
- [ ] `test:e2e` Edição Showcase (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: editar entrada; publicar sem link → 400; com link+README → 200."

### US-032: Leitura pública do Showcase
> Como recrutador/CTO/cliente, quero navegar a galeria e ler o README.
**Bloqueada por**: US-030

- [ ] `app:query` `ListShowcaseQuery` + `GetShowcaseEntryQuery` (~2h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie queries de listagem (filtro release/status, paginado) e detalhe por `idea_number`."
- [ ] `infra:persistence` Leitura de Showcase (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente leitura (cards + detalhe) com SQL."
- [ ] `interface:controller` `GET /api/showcase` + `/{idea}` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie `GET /api/showcase` e `GET /api/showcase/{idea}` **públicos** (sem guard)."
- [ ] `test:unit` Teste das queries (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste filtros por release/status e detalhe."
- [ ] `test:e2e` Leitura pública (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: GET `/api/showcase` sem token → 200; filtro por release; detalhe por idea."

### US-033: Web Showcase
> Como público/equipe, quero as telas do Showcase no Leptos.
**Bloqueada por**: US-031, US-032, US-014

- [ ] `interface:entity` Entidades UI de Showcase (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie `ShowcaseCard`, `ShowcaseDetail`, `ShowcaseForm`."
- [ ] `interface:usecase` Use cases UI de Showcase (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie `ListShowcaseUseCase`, `GetShowcaseEntryUseCase`, `UpdateShowcaseEntryUseCase`."
- [ ] `interface:repository` Repositório HTTP de Showcase (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Crie `IShowcaseApi` (reqwest/server fns); preserve `{errors:[...]}`."
- [ ] `interface:page` Páginas de Showcase (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie `/showcase` e `/showcase/{idea}` públicos; `/showcase/{idea}/edit` protegido (redirect `/login`)."
- [ ] `interface:form-web` Formulário de edição (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Formulário status/link/README; valida `Done` com README+link e exibe erros."
- [ ] `test:unit-web` Testes dos use cases UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste `ListShowcaseUseCase`, `UpdateShowcaseEntryUseCase` com mocks."

### Fechamento EP-003
- [ ] `test:coverage` Cobertura ≥95% Showcase (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Garanta ≥95% lines em domain+application do showcase."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "PR de showcase: fmt/clippy/test/coverage/E2E verdes."
- [ ] `quality:memory-leak` Memory-check Showcase (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode check-memory-rs; sem findings críticos."

---

## EP-004 [TECH]: Enablers (OpenAPI consolidado + Observability)

**Descrição**: `/docs` agregado (utoipa) e telemetria transversal (`/health`, `/metrics`, OTel).
**BC/SD**: enablers (SD-04/SD-05) — não é BC (DEC-004)
**Tamanho**: P
**Dependências**: EP-001, EP-002, EP-003
**Release**: 1
**OpenSpec**: `ep-004-enablers`
**Status (2026-12-14)**: ✅ **Implementado** — US-040/US-041 concluídas; OpenSpec `ep-004-enablers` 14/14; `/docs` + `/api-docs/openapi.json`, `/metrics` Prometheus, tracing OTel opcional e artefato de trace no CI; cobertura ≥95% e memory-check PASS. MVP fechado.

### US-040: OpenAPI consolidado em `/docs`
> Como recrutador/CTO, quero OpenAPI em `/docs`.
**Bloqueada por**: US-027, US-033, US-014

- [ ] `interface:docs` Agregador OpenAPI + Swagger UI (~3h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Crie o agregador `utoipa` (`#[derive(OpenApi)]`) registrando schemas/handlers de Identity/Catalog/Showcase; monte Swagger UI em `/docs`; documente segurança Bearer (claims `sub/role/exp`)."
- [ ] `test:e2e` `/docs` disponível (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: `GET /docs` → 200; o JSON OpenAPI contém endpoints de Identity/Catalog/Showcase."
- [ ] `quality:ci-verify` CI verde dos enablers (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Verifique build/test/coverage verdes com o aggregator."

### US-041: Observability (`/health`, `/metrics`, OTel)
> Como dono/equipe, quero health, métricas e traces.
**Bloqueada por**: US-000, US-004

- [ ] `infra:observability` Middleware de telemetria (~3h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Adicione `/metrics` (axum-prometheus ou manual — PEND-005), `/health` e tracing OTel em 100% das rotas via `tower` (RNF-008)."
- [ ] `infra:cicd` Checks de métricas/traces no CI (~1h)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Inclua no CI verificação de `/metrics` e do job de memória; publique artefatos de trace em teste."
- [ ] `test:e2e` `/metrics` e `/health` (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: `/health` 200 (<20ms), `/metrics` expõe contadores por rota."
- [ ] `quality:memory-leak` Memory-check dos enablers (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode check-memory-rs; confirme sem vazamento em middlewares/pool."

### Fechamento EP-004
- [ ] `quality:ci-verify` CI final do MVP (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Feche com PR final: fmt/clippy/test/coverage(≥95%)/E2E/memory verdes em todo o workspace."

---

## EP-101 [R1]: API Gateway (JWT/rate limit/cache)

**Descrição**: módulo de vitrine R1 — Gateway autenticado para o Protheus mock com ACL, rate limit por usuário e cache de respostas GET.
**BC/SD**: módulo de vitrine R1 (enabler técnico, não é BC do catálogo)
**Dependências**: EP-000, EP-001, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-101-gateway`
**Status (2026-12-14)**: ✅ **Implementado** — endpoints `GET /api/gateway/protheus/{pedidos,clientes}` (Bearer JWT), ACL HTTP para `mock-protheus`, rate limit em janela fixa (`429` + `Retry-After`), cache GET com TTL (`X-Cache: HIT|MISS`, Redis ou in-memory), erros `502/503`, OpenAPI `/docs` e telemetria global; unitários + `gateway_e2e.rs` (sem Postgres/Redis externos).

---

## EP-102 [R1]: Processamento em Lote (CSV/XML)

**Descrição**: módulo de vitrine R1 — upload autenticado/idempotente de pedidos CSV/XML, processamento assíncrono in-process com progresso persistido, relatório completo de erros por linha, métricas e web admin.
**BC/SD**: módulo de vitrine R1 (não é BC do catálogo)
**Dependências**: EP-000, EP-001, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-102-bulk-process`
**Status (2026-12-19)**: ✅ **Implementado (backend + web)** — `POST/GET /api/bulk/jobs`, `GET /api/bulk/jobs/{id}` e `/errors` com Bearer JWT; upload multipart CSV/XML com validação de extensão/sniff/UTF-8/limite e deduplicação SHA-256 por uploader; parsers streaming CSV/XML com erros acumulados (RN-008); persistência sqlx em chunks de 500 (migration `0007_bulk_jobs.sql`); runner Tokio com semáforo, modo síncrono de teste e recuperação no boot; `ApiError::PayloadTooLarge` (413), OpenAPI `/docs` e métricas `bulk_jobs_total`/`bulk_rows_processed_total`; web Leptos `/bulk` (upload via `FileReader` + lista paginada) e `/bulk/{id}` (polling 2s + erros paginados); cobertura unitária + `bulk_e2e.rs`.

---

## EP-103 [R1]: Feature Flags

**Descrição**: módulo de vitrine R1 — gestão administrativa de feature flags por ambiente com rollout percentual determinístico, allowlist de subjects, cache de definição com invalidação, histórico de auditoria, métricas e web admin.
**BC/SD**: módulo de vitrine R1 (enabler técnico, não é BC do catálogo)
**Dependências**: EP-000, EP-001, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-103-feature-flags`
**Status (2026-12-22)**: ✅ **Implementado (backend + web)** — `POST/GET /api/flags`, `GET/PUT /api/flags/{id}`, `POST /api/flags/{id}/archive`, `GET /api/flags/{id}/history` e `GET /api/flags/evaluate/{environment}/{key}` com Bearer JWT, RBAC admin-only nas mutações (403), `ApiError::Conflict` (409) e avaliação determinística SHA-256 com `X-Cache: HIT|MISS`; VOs/aggregate `FeatureFlag`, validação acumulada (RN-008), auditoria com snapshot, cache in-memory com TTL (`FLAGS_CACHE_TTL_SECONDS`) e invalidação nas mutações; migration `0008_feature_flags.sql` (`feature_flags` + `feature_flag_audit`); OpenAPI `/docs` e métricas `feature_flag_evaluations_total`/`feature_flags_changes_total`; web Leptos `/flags` (filtros/criação) e `/flags/{id}` (edição/arquivamento/histórico/simulador de avaliação); cobertura unitária + `flags_e2e.rs`.

---

## EP-104 [R1]: Gerador de PDF de alta performance

**Descrição**: módulo de vitrine R1 — geração de relatórios PDF em streaming (baixo consumo de memória) a partir do portfólio do Catalog ou de conteúdo customizado, com autenticação, métricas e web admin.
**BC/SD**: módulo de vitrine R1 (não é BC do catálogo)
**Dependências**: EP-000, EP-001, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-104-pdf`
**Status (2026-12-23)**: ✅ **Implementado (backend + web)** — `crates/api/src/modules/pdf` com VOs/aggregate `PdfReport` (validação acumulada RN-008), layout A4 lazy (paginação, word wrap, tabelas com cabeçalho repetido) e writer PDF 1.4 próprio em streaming (`PdfChunkStream` com `xref`/offsets reais e chunks ≤ `PDF_CHUNK_BYTES`); endpoints `GET /api/pdf/reports/portfolio` e `POST /api/pdf/reports/custom` com Bearer JWT (`AuthUser`), `application/pdf`, `Content-Disposition`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` e sem `Content-Length`; config `PdfSettings` (`PDF_MAX_SECTIONS`, `PDF_MAX_ROWS`, `PDF_CHUNK_BYTES`) e `PdfRuntime`; métricas `pdf_documents_generated_total`/`pdf_bytes_generated_total`, span `pdf_generate` e OpenAPI `/docs`; sem migration (stateless, leitura via portas do Catalog). Web em `crates/web-leptos/src/features/pdf` (`/pdf` com download do portfólio e relatório customizado via `Blob`). E2E em `crates/api/tests/pdf_e2e.rs`.

---

## EP-105 [R1]: Observabilidade OpenTelemetry

**Descrição**: módulo de vitrine R1 (enabler transversal) — propagação W3C Trace Context, logs estruturados correlacionados, spans de negócio padronizados, métricas Prometheus avançadas (histograma/gauges) e painel operacional no web admin.
**BC/SD**: enabler transversal (não é BC do catálogo)
**Dependências**: EP-000, EP-001, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-105-observability`
**Status (2026-12-26)**: ✅ **Implementado (backend + web)** — `crates/api/src/telemetry` com propagação W3C `traceparent` (ingress + egress no `HttpProtheusAdapter`), `X-Trace-Id` em todas as respostas, logs `LOG_FORMAT=text|json` correlacionados, spans `http_request`/`gateway_protheus`/`bulk_job`/`flag_evaluate`/`flag_change`/`pdf_generate` com atributos e `error=true`/status OTel, histograma `http_request_duration_seconds` com `METRICS_LATENCY_BUCKETS`, gauges `http_requests_in_flight`/`process_start_time_seconds`/`app_info` e SDK OTel sempre ativo com exporter OTLP opcional e sampler `OTEL_SAMPLE_RATIO`; `ObservabilitySettings`/`LogFormat` em `config.rs`; web em `crates/web-leptos/src/features/observability` (`/observability` protegido com parser Prometheus, latência média/p95, rotas e contadores de negócio). E2E em `crates/api/tests/observability_e2e.rs` e `gateway_e2e.rs`.

---

## EP-100 [R1]: Mobile Dioxus

**Descrição**: app mobile Dioxus (iOS/Android via WebView, build desktop para dev) consumindo a API HTTP — Login/Perfil, Home/Dashboard, Projetos (lista/detalhe/criação/edição) e Showcase público (galeria/detalhe) — com sessão/guards, tratamento completo de erros, testes unitários/render/E2E de contrato e pipeline de build nativo opcional.
**BC/SD**: superfície mobile dos BCs existentes (Identity/Catalog/Showcase; cliente HTTP, não é BC novo) + ajuste aditivo no Catalog (`GET /api/projects/{id}`)
**Dependências**: EP-000, EP-001, EP-002, EP-003, EP-004
**Release**: R1 (pós-MVP)
**OpenSpec**: `ep-100-mobile-dioxus`
**Status (2026-12-27)**: ✅ **Implementado (mobile + endpoint Catalog)** — `crates/mobile-dioxus` (Dioxus 0.7.10, features padrão host sem renderer + `desktop`/`mobile`; Clean Architecture por feature `identity`/`catalog`/`showcase`; `ApiClient` tipado com `DUX_API_BASE_URL` compile-time/override injetável, `ApiError::Unauthorized(Vec<String>)`/`External(Vec<String>)` preservando `{errors:[...]}` (RN-008), retry GET 5xx/timeout com atraso configurável, sem retry 4xx e `204` no logout; `SessionManager`/`SessionState` puro + `SessionStoragePort` in-memory + `AuthStore` reativo; `AppServices` composition root; telas Login/Perfil/Home/Projetos lista-detalhe-formulário/Showcase galeria-detalhe; rotas tipadas `/projects/new` antes de `:id` + guards `PrivateRoute`/`PublicOnlyRoute`; `ProjectDraft` com validação local acumulada e `Archived` somente leitura; cache `TtlCache` apenas no Showcase público; CSS estático; 67 testes unitários (domínio/aplicação/services/guards) + 12 render tests com `dioxus-ssr` em `tests/render_screens.rs` + 8 E2E de contrato em `tests/e2e_flows.rs` com stub Axum em porta efêmera). No Catalog, novo `GET /api/projects/{id}` (`AuthUser`, `200 ProjectOutDTO`, `401`, `404 {errors}`, OpenAPI `/docs` e cobertura em `catalog_e2e.rs`). CI com gate de cobertura mobile domain+application ≥95%, `scripts/check-mobile-boundaries.sh`, `Dockerfile`/`Cargo.lock` atualizados, `scripts/check-memory-rs.sh` por pacote e workflow `mobile-native.yml` apenas manual/tag (`dx` 0.7.10, sem assinatura). Docs em `crates/mobile-dioxus/AGENTS.md`.

---
---

## EP-106 [Showcase/complemento]: Trilha Modernização Protheus no Showcase

**Descrição**: complemento do plano (`docs/planning/plano-complemento-portfolio-hub.md`) — trilha pública "Modernização Protheus" no Showcase ligando problema → método (skills Protheus) → prova viva no `mock-protheus`, com 4 novas entradas (`21..24`) sem alterar as 20 ideias originais.
**BC/SD**: BC-02 Showcase (capability `protheus-track` + evolução de 24/track) + `mock-protheus`
**Dependências**: EP-000, EP-001, EP-002, EP-003, EP-004, EP-101
**Release**: complemento (R1)
**OpenSpec**: `ep-106-protheus-showcase-track`
**Status (2026-12-29)**: ✅ **Implementado (backend + mock + web + mobile)** — `Showcase` com `IdeaNumber` `1..=24`, `ShowcaseTrack` (`Portfolio`/`Protheus`) imutável, `seed/ideas.json` com 24 entradas (21 API REST TLPP, 22 Portal do cliente, 23 Modernização strangler, 24 Integração Protheus × marketplaces), migration `0009_showcase_protheus_track.sql` e filtro `track` em `GET /api/showcase`; `GET /api/protheus-track` público com 4 passos (`seed/protheus_track.json`: problema → método/skills Protheus → prova) compostos com as entradas `21..24` e prova viva via ACL (`HttpProtheusTrackProofAdapter`: contrato, idempotência `201→200`, fiscal `422`; `200` + `proof.status=Available|Unavailable`, nunca 500 por mock fora). `mock-protheus` com `POST /mock/protheus/pedidos` idempotente (`Idempotency-Key`, `201`/`200`+`Idempotent-Replay`/`409`/`400`) e `POST /mock/protheus/fiscal/validar` (`200`/`422`, `NCM`/`EAN`/`CSOSN` sempre da fonte). Web: `/protheus` público em `features/protheus`, filtro de trilha no Showcase e item "Trilha Protheus" no shell. Mobile: `1..=24` + `track` no detalhe. E2E `showcase_e2e.rs`/`protheus_track_e2e.rs`, OpenAPI `/docs` e span `protheus_track_proof`.

---

## EP-107 [MVP]: Precificador/Auditor Mercado Livre

**Descrição**: MVP nº 1 do complemento (`docs/planning/plano-complemento-portfolio-hub.md`) — novo BC `ml-pricing` no monólito (API + Web) para substituir a planilha de margens do dono: ofertas/anúncios com custo do fornecedor, tarifa, frete, "você recebe", margem alvo, preço atual/sugerido, relatório de divergências e importação assistida CSV. Dados fiscais (`NCM`/`EAN`/`CSOSN`) sempre da fonte, sem default.
**BC/SD**: BC-04 `ml-pricing` (SD-07 Core do produto precificador) · `crates/api/src/modules/ml_pricing` · `crates/web-leptos/src/features/ml_pricing` · rota `/api/pricing`
**Dependências**: EP-000, EP-001, EP-004 (Identity/JWT, shared-kernel, tooling/observabilidade); EP-002/EP-003 **não** são dependência de dados (Catalog Separate Ways — DEC-022)
**Release**: `MVP complemento` (MVP nº 1)
**OpenSpec (planejamento/backlog)**: `ml-pricer-mvp` (skip_specs) · **OpenSpec (implementação)**: `ep-107-ml-pricer` (implementada)
**Critério de pronto**: a planilha de margens atual do dono é **substituída pela tela do Hub** (importar/cadastrar ofertas → painel de margens → detalhe/simulação com preço sugerido → relatório de divergências), com cenários A–H verdes, cobertura ≥95% domain+application, E2E do fluxo crítico, `/docs`/`/metrics` e memory-check.
**Escopo**: RF-015..RF-023 (ofertas, cálculo, preço sugerido, divergências, importação CSV, dados fiscais, web admin, API/OpenAPI/telemetria).
**Fora do escopo**: escrita/ajuste automático de anúncio, campanhas e publicação no Mercado Livre; API real do ML/fornecedor; impostos; mobile; multi-tenant/owner; vínculo ao Catalog; exportação CSV/PDF; múltiplos custos por faixa/quantidade.
**Telas (web)**: `/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences`; item "Precificador" no shell (todas sob `RequireAuth`).
**Dados/hipóteses**: `docs/discovery/ml-pricer/*`; PEND-009..PEND-018 validadas no gate T10/T11 (`docs/discovery/ml-pricer/validation.md`).
**Status (2026-12-31)**: ✅ **Implementado (backend + web)** — `crates/api/src/modules/ml_pricing` (VOs/`Offer`/`MarginCalculator`/`DivergencePolicy`, portas, use cases/queries, sqlx, CSV ACL, migration `0010_ml_pricing_offers.sql`, endpoints `/api/pricing/*` com `AuthUser`, OpenAPI `ml-pricing`, métricas `pricing_*`, spans `pricing_calculate`/`pricing_import`), web `crates/web-leptos/src/features/ml_pricing` (`/pricing`, `/pricing/offers/new`, `/pricing/offers/{id}`, `/pricing/import`, `/pricing/divergences` + item "Precificador"), testes unitários (≥95% domain+application) e E2E `ml_pricing_e2e.rs`; PEND-009..PEND-018 confirmadas em 2026-12-31 (`validation.md`).

### US-050: VOs + aggregate `Offer` (gestão de ofertas/anúncios)
> Como dono/operador, quero cadastrar/editar/listar/detalhar/excluir ofertas com custo, tarifa, frete, preço, margem alvo e dados fiscais validados, para refletir a operação real sem erro manual.
**Bloqueada por**: US-001, US-004, US-010
**Telas e fluxos (web)**: `/pricing/offers/new` (criar, `POST /api/pricing/offers`, form Sim); `/pricing/offers/{id}` (detalhe/editar/excluir, `GET/PUT/DELETE /api/pricing/offers/{id}`, form Sim).

- [x] `domain:vo` VOs de `ml-pricing` (~3h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie em `crates/api/src/modules/ml_pricing/domain/value_objects` os VOs `OfferId`, `OfferCode` (trim+maiúsculas, 1..=64), `ProductTitle` (2..=200), `Money` (centavos `i64`, sem `f64`), `BasisPoints` (`u32`, 0..=10.000), `SupplierCost` (≥0), `MarketplaceFee` (percent_bps+fixed_cents ≥0), `ShippingCost` (≥0), `SalePrice` (>0), `TargetMargin` (0..=10.000), `Ncm` (8 dígitos), `Ean` (GTIN 8/12/13/14), `Csosn` (3 dígitos), `TaxData` (opcionais, sem default), `OfferStatus` (`Active`/`Inactive`), `DivergenceKind` e `DivergenceSeverity`. Retorne `DomainResult` acumulando a lista completa de erros (RN-010/RN-014/RN-015)."
- [x] `domain:entity` Aggregate `Offer` (~3h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie o aggregate root `Offer` (id, code, title, supplier_cost, fee, shipping_cost, current_price, target_margin, tax_data, status, created_at/updated_at) com `create`/`reconstitute`/`update_*`/`activate`/`deactivate`, validação acumulada (`DomainErrors`, RN-008/RN-014) e `code` normalizado; `tax_data` nunca recebe default (RN-015); sem referências a outros BCs."
- [x] `domain:repository` Portas de `ml-pricing` (~2h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Defina traits assíncronas em `domain/ports`: `OfferRepository` (`save`, `find_by_id`, `find_by_code`, `delete`), `OfferReadRepository` CQRS (`list(filter, page) -> Page<OfferSummary>`, `find_detail(id)`, `list_divergences(filter, page) -> Page<DivergenceView>`), `OfferImportPort` (`parse_csv(bytes) -> Vec<ImportRow>`) e a porta futura `MarketplaceCatalogPort` (leitura, sem adapter no MVP). Sem Axum/sqlx no domínio."
- [x] `test:unit` Testes de VOs/`Offer` (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste cenários A/G/H de `docs/discovery/ml-pricer/elicitation.md`: oferta válida; custo zero; `NCM=123`/`EAN=123`/`CSOSN=12` → 3 erros acumulados; preço ≤0/margem >100% → lista completa; `tax_data` vazio permanece `None`; `code` normalizado."

### US-051: Cálculo de "você recebe", lucro, margem e preço sugerido
> Como dono/operador, quero ver "você recebe", lucro, margem atual e preço sugerido e simular cenários, para decidir preço e atingir a margem alvo sem a planilha.
**Bloqueada por**: US-050
**Telas e fluxos (web)**: `/pricing/offers/{id}` (bloco de cálculo + simular, `GET /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, form Parcial); `/pricing` (colunas de margem/sugerido, `GET /api/pricing/offers`).

- [x] `domain:service` `MarginCalculator`/`PricingPolicy` (~3h)
  - **Agent:** `Core Domain Service (Rust)`
  - **Prompt:** "Implemente o domain service puro `MarginCalculator` com aritmética inteira (`i128` intermediário, sem `f64`): `you_receive = preço − tarifa% − tarifa_fixa − frete`; `profit = you_receive − custo`; `margin_bps = round_half_up(profit*10000/preço)`; `suggested_price = round_half_up((custo+frete+tarifa_fixa)*10000/(10000−fee_bps−target_margin_bps))`; denominador ≤0 → `DomainErrors` (nunca NaN/infinito). Marcar `[suposição]` RN-011/012/013 (PEND-009/010/012/018)."
- [x] `app:dto` DTOs de `ml-pricing` (~2h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie `OfferInDTO`, `OfferOutDTO`, `OfferSummaryDTO`, `PricingSimulationInDTO/OutDTO`, `OfferImportReportDTO`/`ImportRowErrorDTO`, `DivergenceOutDTO`/`DivergenceReportDTO` com serde + `ToSchema` (utoipa), usando centavos/bps."
- [x] `app:usecase` `Create/Update/DeleteOfferUseCase` (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie os use cases de criação/edição/exclusão de `Offer` via `OfferRepository`; validar VOs/aggregate com lista completa de erros (RN-008/RN-014); garantir `code` único (conflito → erro de domínio mapeado a 409); aplicar `AuthUser` (RN-018)."
- [x] `app:usecase` `SimulatePricingUseCase` (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `SimulatePricingUseCase` que valida a entrada (VOs, sem persistir), chama `MarginCalculator` e `DivergencePolicy` e retorna `PricingSimulationOutDTO` (você recebe, lucro, margem bps, preço sugerido, divergências). Erros acumulados (RN-008)."
- [x] `app:query` `GetOfferQuery` + `ListOffersQuery` (~2h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie queries CQRS de detalhe (oferta + cálculo + divergências) e listagem paginada/filtrada (code/título/severidade/status) usando `OfferReadRepository` e `MarginCalculator`/`DivergencePolicy`."
- [x] `test:unit` Testes de cálculo/use cases/query (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste `MarginCalculator` nos cenários A/B/C/E/F (valores exatos) e D (erro de domínio); simulação sem persistência; CRUD de oferta (duplicidade/erros acumulados); listagem/filtros/paginação."

### US-052: Relatório de divergências de anúncio
> Como dono/operador, quero um relatório de divergências com severidade e filtros, para priorizar anúncios com prejuízo, margem abaixo do alvo, custo ausente ou dado fiscal ausente/inválido.
**Bloqueada por**: US-051
**Telas e fluxos (web)**: `/pricing/divergences` (filtrar/listar por severidade/tipo, `GET /api/pricing/divergences`, filtros; link para `/pricing/offers/{id}`).

- [x] `domain:service` `DivergencePolicy` (~2h)
  - **Agent:** `Core Domain Service (Rust)`
  - **Prompt:** "Implemente `DivergencePolicy` puro com RN-016 `[suposição]`: `Loss` (lucro <0) Critical; `MarginBelowTarget` High se gap ≥500 bps / Medium se <500 bps; `MissingCost` (custo=0) Medium; `MissingTaxData` Low; `InvalidTaxData` Low (diagnóstico). Sem I/O; retorna lista de divergências."
- [x] `app:query` `ListDivergencesQuery` (~2h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie `ListDivergencesQuery` paginada/filtrada por `severity`/`kind` via `OfferReadRepository::list_divergences`, com ordenação estável e link/ids da oferta; combine com `MarginCalculator`/`DivergencePolicy`."
- [x] `test:unit` Testes de `DivergencePolicy`/query (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste cenários E (`Loss`/Critical), F (`MarginBelowTarget`/Medium e High quando gap ≥500 bps), G (`MissingCost`/Medium + `MissingTaxData`/Low); oferta sem divergência não aparece; filtros por severity/kind."

### US-053: Importação assistida CSV com validação e relatório de rejeitadas
> Como dono/operador, quero importar minha planilha CSV de ofertas com validação linha a linha e relatório de erros, para migrar a operação sem digitar tudo e sem perder dados fiscais.
**Bloqueada por**: US-050
**Telas e fluxos (web)**: `/pricing/import` (upload/colagem CSV + relatório de erros, `POST /api/pricing/import`, form Sim).

- [x] `app:usecase` `ImportOffersUseCase` (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie `ImportOffersUseCase` que usa `OfferImportPort::parse_csv`, valida linhas/colunas com `Offer`/VOs acumulando erros (RN-014), faz `upsert` por `code` das linhas válidas (`OfferRepository`) e retorna `OfferImportReportDTO` (`totalRows/acceptedRows/rejectedRows/errors[{line,field,message}]`); linha inválida não persiste parcialmente; respeita limites (`PRICING_IMPORT_MAX_BYTES`/`MAX_ROWS` → 413/400)."
- [x] `infra:adapter` `CsvOfferImportSource` + limites config (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente `CsvOfferImportSource` (ACL CSV) em `infrastructure`: cabeçalho canônico de 11 colunas (`spreadsheet-analysis.md`), parser decimal → centavos/bps sem `f64`, UTF-8/BOM, vírgula/ponto, linhas vazias/duplicadas, erros por linha/campo; limites `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS` em `config.rs`."
- [x] `test:unit` Testes de importação (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste CSV de amostra: SKU-001/002/004 aceitos; SKU-003 rejeitado com 3 erros (NCM/EAN/CSOSN); upsert por `code`; relatório por linha/campo; cabeçalho inválido/vazio → erro; limite de linhas/bytes."

### US-054: API REST autenticada + OpenAPI + métricas do precificador
> Como cliente web/operador, quero endpoints autenticados com `{errors:[...]}`, OpenAPI e métricas, para consumir o precificador com segurança, contrato claro e observabilidade.
**Bloqueada por**: US-050, US-051, US-052, US-053
**Telas e fluxos (web)**: N/A (contrato consumido por US-055).

- [x] `infra:persistence` `OfferSqlxRepository` + `OfferReadSqlxRepository` (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente os adapters sqlx (PgPool) do BC: escrita (`save` com upsert/`find_by_id`/`find_by_code`/`delete`) e leitura CQRS (`list`, `find_detail`, `list_divergences` com filtros/paginação) no schema próprio `ml_pricing_offers`; sem join cross-BC; mapeie row↔`Offer` (centavos/bps; fiscais `NULL`)."
- [x] `infra:migration` Migration `0010_ml_pricing_offers.sql` (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie `migrations/0010_ml_pricing_offers.sql` (`ml_pricing_offers`: id uuid pk, code text unique, title, supplier_cost_cents, fee_percent_bps, fee_fixed_cents, shipping_cost_cents, current_price_cents, target_margin_bps, ncm/ean/csosn nullable, status, created_at/updated_at). Sem FK cross-BC."
- [x] `interface:controller` Rotas/handlers `/api/pricing/*` (~3h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie as rotas Axum com `AuthUser`: `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, `POST /api/pricing/import` (multipart CSV com `DefaultBodyLimit` → 413), `GET /api/pricing/divergences`; status 201/200/204/400/401/404/409/413 com `{errors:[...]}` (RN-008); handlers finos."
- [x] `interface:docs` Anotações utoipa de `ml-pricing` (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote DTOs (`ToSchema`) e handlers (`#[utoipa::path]`) do BC no agregador OpenAPI com tag `ml-pricing` e descrições de auth/erros; expor em `/docs` e `/api-docs/openapi.json`."
- [x] `infra:observability` Spans/métricas/config de `ml-pricing` (~2h)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Registre no `telemetry` os spans `pricing_calculate`/`pricing_import` e os contadores `pricing_*` (ex.: `pricing_offers_changes_total`, `pricing_divergences_detected_total`, `pricing_import_rows_total`) em `/metrics`; exponha `PRICING_IMPORT_MAX_BYTES`/`PRICING_IMPORT_MAX_ROWS` e atualize `.env.example`."
- [x] `test:e2e` E2E de contrato do BC (~3h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Crie `crates/api/tests/ml_pricing_e2e.rs` com stub/Postgres de teste: 401 sem token/inválido; CRUD 201/200/204/400/404/409; simulate 200 e erro D 400; import 200 com relatório (cenário H) e 400/413; divergences com filtros; `/docs` com tag `ml-pricing`; `/metrics` com `pricing_*`."

### US-055: Web admin do precificador (painel, CRUD, importação, divergências)
> Como dono/operador, quero as telas do precificador no shell admin, para substituir a planilha de margens no dia a dia.
**Bloqueada por**: US-054, US-014
**Telas e fluxos (web)**: `/pricing` (painel/lista de margens, `GET /api/pricing/offers`, filtros); `/pricing/offers/new` (criar, `POST`, form Sim); `/pricing/offers/{id}` (detalhe/edição/calcular/simular/excluir, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, form Sim); `/pricing/import` (upload/colagem CSV + relatório, `POST /api/pricing/import`, form Sim); `/pricing/divergences` (relatório por severidade/tipo, `GET /api/pricing/divergences`).

- [x] `interface:entity` Entidades UI do precificador (~2h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie em `crates/web-leptos/src/features/ml-pricing/domain` as entidades/DTO espelho `OfferSummary`, `OfferDetail`, `OfferForm`, `PricingCalculation`, `DivergenceItem`, `DivergenceReport`, `ImportReport` com serde (centavos/bps) e conversões de exibição (R$/%), sem regra de negócio."
- [x] `interface:usecase` Use cases UI do precificador (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie os use cases de UI `ListOffersUseCase`, `GetOfferUseCase`, `SaveOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase`, `ImportOffersUseCase`, `ListDivergencesUseCase` orquestrando os repositórios HTTP e preservando `{errors:[...]}` (RN-008)."
- [x] `interface:repository` Repositórios HTTP do precificador (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Implemente `IOfferApi`/`OfferApi`, `IImportApi`/`ImportApi`, `IDivergenceApi`/`DivergenceApi` via HTTP (reqwest/server fns) contra `/api/pricing/*` com Bearer token e mapeamento de erros `{errors:[...]}` (RN-008); sem chamar domínio in-process (DEC-015)."
- [x] `interface:page` Páginas `/pricing`, `/pricing/offers/{id}` e `/pricing/divergences` (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie as páginas do painel de margens (`/pricing` com filtros, paginação, estado vazio com CTAs e colunas de margem/sugerido), detalhe/edição (`/pricing/offers/{id}` com cálculo e divergências) e relatório (`/pricing/divergences` com severidade/tipo e link ao detalhe) em `features/ml-pricing/presentation`, seguindo o shell existente e acessibilidade WCAG 2.2 AA (RNF-024)."
- [x] `interface:form-web` Formulários de oferta e importação (~3h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Crie os formulários de criação/edição de oferta (campos em R$/% convertidos para centavos/bps; `ncm`/`ean`/`csosn` opcionais sem default; lista completa de erros) e o de importação assistida em `/pricing/import` (upload via `FileReader`/multipart ou colagem + relatório `line/field/message`), com validação de apresentação apenas (DEC-015) e acessibilidade (labels/foco/erros associados)."
- [x] `interface:shell` Item "Precificador" no shell + rotas protegidas (~1h)
  - **Agent:** `Config Shared Web (Leptos)`
  - **Prompt:** "Adicione o item 'Precificador' no menu do shell admin e registre as rotas `/pricing`, `/pricing/offers/new`, `/pricing/offers/:id`, `/pricing/import`, `/pricing/divergences` sob `RequireAuth` (RN-018); sem rotas públicas nem mobile (DEC-030)."
- [x] `test:unit` Testes de apresentação/use cases UI (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste os use cases UI e mapeamentos de DTO/erros `{errors:[...]}`, formatação centavos→R$ e bps→%, estado vazio e filtros; render tests da página quando aplicável."

### Fechamento EP-107
- [x] `test:coverage` Cobertura ≥95% domain+app do `ml_pricing` (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Rode `cargo llvm-cov` e garanta ≥95% lines em `crates/api/src/modules/ml_pricing/{domain,application}`; anexe o resumo ao PR."
- [x] `test:e2e` E2E do fluxo crítico do precificador (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Exercite o fluxo crítico ponta a ponta com API real/Postgres: login → importar CSV (ou criar oferta) → painel de margens → detalhe/simulação/preço sugerido → divergências; valide 401, `{errors:[...]}`, cenários A–H e relatório de importação."
- [x] `quality:ci-verify` Pipeline verde do EP-107 (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (incluindo `ml_pricing_e2e`) e o build do `web-leptos`; corrija até o CI verde (RNF-022)."
- [x] `quality:memory-leak` Memory-check do EP-107 (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode `bash scripts/check-memory-rs.sh` e confirme ausência de findings críticos no fechamento do épico (RNF-025)."
- [x] `docs:agents` Atualizar docs/AGENTS/backlog/OpenSpec (~1h)
  - **Agent:** `Config AGENTS.md`
  - **Prompt:** "Atualize `AGENTS.md` (raiz, `crates/api`, `crates/web-leptos`), `docs/planning/portfolio-base/backlog.md` (status do EP-107) e as specs/change `ep-107-ml-pricer`; não versionar planilha real/dados de fornecedor (RNF-023)."

### Cobertura EP-107 nas tasks (RN-010..RN-019)

| RN | Regra | Story(ies) | Task(s) que garantem |
|---|---|---|---|
| RN-010 | Dinheiro em centavos + bps; sem `f64` | US-050, US-051 | `domain:vo` Money/BasisPoints + `domain:service` MarginCalculator + testes |
| RN-011 | "Você recebe"/lucro/margem (`[suposição]`) | US-051 | `domain:service` MarginCalculator + `test:unit` A/B/C/E/F |
| RN-012 | Preço sugerido + inviabilidade (`[suposição]`) | US-051 | `domain:service` MarginCalculator + `test:unit` D |
| RN-013 | Arredondamento half-up (`[suposição]`) | US-051 | `domain:service` MarginCalculator + `test:unit` B/C |
| RN-014 | Validação acumulada (`DomainErrors`) | US-050, US-053, US-054 | `domain:vo`/`domain:entity` Offer + `interface:controller` `{errors}` + E2E |
| RN-015 | Dados fiscais da fonte, sem default | US-050, US-052, US-053 | `domain:vo` TaxData/Ncm/Ean/Csosn + `domain:service` DivergencePolicy + import |
| RN-016 | Critérios/severidade de divergência (`[suposição]`) | US-052 | `domain:service` DivergencePolicy + `test:unit` E/F/G |
| RN-017 | Importação assistida somente leitura | US-053 | `app:usecase` ImportOffersUseCase + `infra:adapter` CsvOfferImportSource |
| RN-018 | Acesso autenticado compartilhado | US-050, US-054, US-055 | `interface:controller` AuthUser + `interface:shell` RequireAuth + E2E 401 |
| RN-019 | Limite do MVP (somente leitura ML) | Todos | Escopo/portas sem adapter de escrita ML + revisão |

> **Totais EP-107**: 6 stories (US-050..US-055) · **34 tasks** de implementação (inside-out: domain → application → infrastructure → interfaces::http → web → testes → qualidade/docs). Cobertura RN: **10/10**; RF: **9/9** (ver `traceability.md` §8).

---

## EP-108 [Showcase/R1]: Showcase imersivo — mídias, modal e hover preview

**Descrição**: modernização da vitrine pública `/showcase` para eliminar links quebrados e dar profundidade à apresentação: galeria de fotos/vídeos curtos e descrição detalhada por entrada, links de demo/repositório confiáveis, cards modernos com tilt/spotlight, modal imersivo com carrossel, hover preview de links (site/GitHub) com intenção de hover e edição administrativa das novas informações.
**BC/SD**: BC-02 Showcase (evolução aditiva do aggregate/contrato) + web público (`crates/web-leptos/src/features/showcase`)
**Dependências**: EP-000, EP-003, EP-004, EP-106 (24 entradas/trilha); EP-107 apenas como referência de padrão de telas/form admin (sem dependência de dados)
**Release**: complemento (R1)
**OpenSpec**: `ep-108-showcase-immersive` (proposta/design/specs/tasks criados)
**Status (2027-01-01)**: ✅ **Implementado (backend + web)** — `crates/api/src/modules/showcase` (VOs de mídia/conteúdo rico, aggregate com `details_md`/`repo_link`/`demo_link_label`/`media`, `ShowcaseSettings` `SHOWCASE_MEDIA_MAX_ITEMS`/`SHOWCASE_MEDIA_MAX_URL_LEN`, DTOs com `cover_media_url`/`media_count`, persistência sqlx atômica em `showcase_entry_media` via migration `0011_showcase_media.sql`, `UpdateShowcaseEntryUseCase` com omitido-preserva/vazio-limpa, OpenAPI `showcase` e E2E `showcase_e2e.rs`), web `crates/web-leptos/src/features/showcase` (galeria imersiva com pills/tilt/spotlight, modal em `?quadro={idea}` + `MediaCarousel`, `LinkPreviewPopover` com intent/safe bridge/teclado/toque, detalhe rico e edição protegida com `MediaEditor`, máquinas puras em `domain/state.rs` e CSS aurora/glassmorphism com `prefers-reduced-motion`); cobertura backend `showcase/{domain,application}` 98,83% linhas/99,33% regiões, workspace/fmt/clippy/leptos build/memory-check verdes.
**Escopo**: mídias por entrada (`Photo`/`Video` com pôster/alt/caption/ordem), `details_md`, `repo_link`, `demo_link_label`, `cover_media_url`/`media_count` nos cards, edição protegida (`PUT /api/showcase/{idea}` + `/showcase/{idea}/edit`), modal imersivo com carrossel e deep link `?quadro={idea}`, hover preview de links com site + GitHub, acessibilidade WCAG 2.2 AA, performance (lazy/vídeo mudo pausado) e `prefers-reduced-motion`.
**Fora do escopo**: upload binário/object storage, galeria no mobile Dioxus, integração real com provedor de IA, checagem online de disponibilidade de links, geração de OG image/analytics.
**Sugestões registradas (design moderno + IA, roadmap)**: autoria assistida por IA (descrição detalhada/alt-text/tags com aprovação humana via `ShowcaseContentAssistantPort`), busca semântica/command palette, chat RAG por projeto, OG image dinâmica por entrada, analytics de engajamento, transições com View Transitions API.

### US-060: Conteúdo rico e links confiáveis no Showcase (backend)
> Como dono/visitante, quero mídias, descrição detalhada e links válidos por entrada, para a vitrine não exibir sites inexistentes e apresentar o sistema com profundidade.
**Bloqueada por**: US-001, US-004, US-030, US-031

- [x] `domain:vo` VOs de mídia e conteúdo rico (~3h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie `MediaKind`, `MediaUrl` (https ou caminho `/` sem `//`/`..`), `MediaAltText`, `MediaCaption`, `MediaThumbnailUrl`, `MediaAsset`, `MediaGallery` (limite configurável, ordem normalizada), `DetailedDescription`, `RepositoryLink` e `DemoLinkLabel` com `DomainResult` acumulando erros (RN-008); skill `core-value-object-rs`."
- [x] `domain:entity` Evoluir aggregate `ShowcaseEntry` (~3h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Adicione `details_md`, `repo_link`, `demo_link_label`, `media` e métodos `change_details`/`change_repo_link`/`change_demo_link_label`/`replace_media`, preservando `publish` (README+demo), `track` imutável e validação acumulada; skill `core-entity-rs`."
- [x] `test:unit` Testes de domínio de mídia/aggregate (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste mídias válidas, erros acumulados (alt ausente, vídeo sem pôster, URL inválida, limite), ordem normalizada, limpeza/preservação e regressão de publish/trilha (`cargo test -p api showcase::domain`)."
- [x] `app:dto` DTOs/projeções do Showcase (~2h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Estenda `ShowcaseEntryInDTO`/`OutDTO`/`ShowcaseCardDTO`/detalhe com `details_md`, `repo_link`, `demo_link_label`, `media[]`, `cover_media_url` e `media_count` (+`ToSchema`); skill `core-dto-rs`."
- [x] `app:usecase` `UpdateShowcaseEntryUseCase` + queries (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Aplique os novos campos no update com semântica 'omitido preserva / vazio limpa', injete `ShowcaseSettings` e atualize List/Get para capa/contagem/mídias/descrição/links; skills `core-use-case-rs`/`core-query-cqrs-rs`."
- [x] `test:unit` Testes de aplicação do Showcase (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste atualização/limpeza/preservação de mídias e links, mapeamento de capa/contagem/ordem, erros acumulados e limites (`cargo test -p api showcase::application`)."
- [x] `infra:migration` Migration `0011_showcase_media.sql` (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Adicione colunas `details_md`/`repo_link`/`demo_link_label` com checks em `showcase_entries` e crie `showcase_entry_media` (unique `(idea_number, position)`, vídeo exige `thumbnail_url`, FK `ON DELETE CASCADE`); skill `config-sqlx-rs`."
- [x] `infra:persistence` Repositórios sqlx + seed preservando (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente persistência/substituição atômica de mídias, leitura de card (capa/contagem) e detalhe ordenado, e garanta que `bulk_upsert_seed` não limpe mídias/descrição/links; skill `backend-data-rs`."
- [x] `infra:config` `ShowcaseSettings` e env (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Adicione `SHOWCASE_MEDIA_MAX_ITEMS` (default 8) e `SHOWCASE_MEDIA_MAX_URL_LEN` (default 2048) em `config.rs`/`.env.example`, injetados na composição."
- [x] `interface:controller` Handlers `GET/PUT /api/showcase` (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Atualize os handlers existentes para os novos campos mantendo 200/400/401/404 e `{errors:[...]}` sem criar endpoints novos; skill `backend-controller-rs`."
- [x] `interface:docs` OpenAPI do Showcase (~1h)
  - **Agent:** `API Docs (Rust / utoipa)`
  - **Prompt:** "Anote os novos campos/DTOs no agregador OpenAPI `/docs`; skill `api-docs-rs`."
- [x] `test:e2e` E2E Showcase estendido (~3h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Estenda `crates/api/tests/showcase_e2e.rs` com leitura pública (capa/contagem/mídia/descrição/links), edição, erros acumulados, limite, limpeza/preservação, 401/404 e re-seed preservando mídias; skill `test-e2e-rs`."

### US-061: Edição administrativa de mídias, descrição e links (web)
> Como usuário autenticado, quero editar mídias/descrição/links na tela da entrada, para manter a vitrine rica e sem links quebrados.
**Bloqueada por**: US-060, US-014, US-033

- [x] `interface:entity` Modelos/DTOs e máquinas de estado puras (~3h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Estenda os DTOs espelho do Showcase (`MediaAsset`, `MediaKind`, `details_md`, `repo_link`, `demo_link_label`, `cover_media_url`, `media_count`) e crie `CarouselState`, `HoverPreviewState` e `MediaEditorState` puros com testes; skill `frontend-entity-leptos`."
- [x] `interface:usecase` Use cases/ports do Showcase (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Atualize os use cases/ports de leitura/edição para novos campos e operações de mídia, preservando `{errors:[...]}`; skill `frontend-usecase-leptos`."
- [x] `interface:repository` `HttpShowcaseApi` estendido (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Serialização/desserialização dos novos campos e erros completos no repositório HTTP; skill `frontend-repository-leptos`."
- [x] `interface:form-web` Editor de mídias/descrição/links (~3h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Atualize `/showcase/{idea}/edit` com descrição detalhada, `repo_link`, `demo_link_label` e editor de mídias (adicionar/remover/reordenar, Photo/Video, URL/thumbnail/alt/caption, pré-visualização) exibindo a lista completa de erros; skill `frontend-form-leptos`."
- [x] `test:unit-web` Testes web do Showcase (~2h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste máquinas de estado, use cases, mapeamento de erros e fallback sem mídia (`cargo test -p web-leptos`)."

### US-062: Galeria imersiva com modal e carrossel (web)
> Como visitante, quero uma vitrine moderna onde clicar no card abre um modal com fotos/vídeos e descrição detalhada, para conhecer o sistema sem cair em site inexistente.
**Bloqueada por**: US-061

- [x] `infra:web` Features `web-sys`/timers wasm (~1h)
  - **Agent:** `Config Project (Leptos)`
  - **Prompt:** "Habilite features `web-sys` (PointerEvent/KeyboardEvent/HtmlVideoElement/DomRect/Node) e timers apenas em `cfg(target_arch = \"wasm32\")`, sem browser APIs no SSR; skill `config-project-leptos`."
- [x] `interface:styles` Design system da vitrine (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Adicione em `style/main.css` aurora/gradiente, glassmorphism, tilt/spotlight, animações de modal/carrossel/skeleton e `prefers-reduced-motion`; skill `frontend-page-leptos`."
- [x] `interface:page` Galeria + `ShowcaseCard` modernizados (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Refatore `/showcase` com filtros em pills animadas, cards com mídia de capa lazy, tilt 3D/spotlight via `pointermove`, badges e fallback 'Demo em breve' sem link quebrado; skill `frontend-page-leptos`."
- [x] `interface:page` Modal imersivo + carrossel de mídias (~4h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie `ShowcaseMediaModal` + `MediaCarousel` com abertura por clique sincronizada em `?quadro={idea}`, carrossel de fotos/vídeos (arraste/inércia/setas/thumbnails/dots), descrição detalhada, links demo/GitHub, 'Ver página completa', foco preso/restaurado, `Esc`, vídeo mudo/loop pausado ao fechar e fallback sem mídia; skill `frontend-page-leptos`."
- [x] `interface:page` Detalhe `/showcase/{idea}` atualizado (~1h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Exiba mídias/descrição detalhada/links no detalhe público mantendo a página completa acessível a partir do modal; skill `frontend-page-leptos`."

### US-063: Hover preview de links com site e GitHub (web)
> Como visitante, quero passar o mouse no link de demo e ver uma prévia com foto/vídeo, link do site e GitHub, para decidir se abro o destino.
**Bloqueada por**: US-062

- [x] `interface:page` `LinkPreviewPopover` (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Implemente hover/focus preview do link de demo (texto = rótulo/título, abertura com intenção 150ms, permanência ao entrar no quadro/safe bridge, fechamento com tolerância 200ms/`Esc`, suporte a toque, mídia estática/vídeo mudo/loop e botões de site/GitHub apenas quando configurados); skill `frontend-page-leptos`."
- [x] `test:unit-web` Testes do hover preview (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste a máquina de estado do hover (Pending/Open/Closing, cancelamento, toque/teclado) e fallbacks (`cargo test -p web-leptos`)."

### Fechamento EP-108
- [x] `test:coverage` Cobertura ≥95% domain+application do Showcase (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Rode `cargo llvm-cov` e garanta ≥95% lines em `crates/api/src/modules/showcase/{domain,application}`; anexe o resumo ao PR."
- [x] `quality:ci-verify` Pipeline/DoD completo (~1h)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `cargo leptos build`; corrija regressões; skill `config-cicd-rs`."
- [x] `quality:memory-leak` Memory-check Rust (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode `bash scripts/check-memory-rs.sh` e confirme ausência de findings críticos."
- [x] `docs:agents` Atualizar docs/AGENTS/backlog/OpenSpec (~1h)
  - **Agent:** `Config AGENTS.md`
  - **Prompt:** "Atualize `AGENTS.md` (raiz, `crates/api`, `crates/web-leptos`), status do EP-108 no backlog e specs/main; valide `openspec validate ep-108-showcase-immersive --strict`; skill `config-agents-md`."

> **Totais EP-108**: 4 stories (US-060..US-063) · **27 tasks** (inside-out: domain → application → infrastructure → interfaces/http → web → apresentação → qualidade/docs). Delta de capability: `showcase` (arquivado em `openspec/changes/archive/2027-01-01-ep-108-showcase-immersive/specs/showcase/spec.md`; spec principal em `openspec/specs/showcase/spec.md`).

---

## EP-109 [Mobile/R1]: Design profissional do app mobile

**Descrição**: elevar a UI do app `crates/mobile-dioxus` de um layout funcional para uma experiência móvel profissional — design system, componentes reutilizáveis, hierarquia visual, estados de feedback e consistência com a identidade do Portfolio Hub — sem alterar contratos da API nem regras de negócio.
**BC/SD**: camada de apresentação do app mobile (`presentation`, `widgets`, `navigation`, `assets/style.css`; sem BC novo)
**Dependências**: EP-100, EP-106, EP-108
**Release**: R1
**OpenSpec**: `ep-109-mobile-design` (a propor)
**Status (2027-01-01)**: **Planejado — próximo passo (não implementado)**
**Escopo**:
- Design system mobile: tokens de cor, tipografia, espaçamento, raio, sombra e movimento; tema claro/escuro conforme preferência do sistema; safe areas e acessibilidade (contraste, foco, áreas de toque ≥44px).
- Componentes reutilizáveis: botões, inputs, cards, chips/badges, topbar, bottom nav com estado ativo, loading/skeleton e estados vazio/erro.
- Revisão visual das telas Login, Perfil, Home, Projetos (lista/detalhe/formulário) e Showcase (galeria/detalhe), com layout mobile-first e feedback de carregamento/erro/sucesso.
- Atualização dos render tests e validação visual no emulador Android e no desktop.
**Fora do escopo**: mudanças de API/domínio/contrato, novos fluxos de negócio, persistência de sessão, offline, push/notificações nativas, publicação em lojas e redesign do web.

### US-064: Design system, shell e componentes base do mobile
> Como usuário do app, quero uma interface consistente e moderna em todas as telas, para perceber o Portfolio Hub como produto profissional.
**Bloqueada por**: EP-100

- [ ] `interface:styles` Tokens visuais e base CSS mobile (~2h)
  - **Agent:** `Core Dioxus Widget (Rust)`
  - **Prompt:** "Defina em `crates/mobile-dioxus/assets/style.css` tokens de cor/tipografia/espaçamento/raio/sombra/movimento, tema claro/escuro conforme preferência do sistema, safe-area e estados de foco; preserve ou atualize em conjunto as classes usadas pelos widgets/telas, sem novas dependências no crate; skill `core-dioxus-widget-rs`."
- [ ] `interface:widgets` Biblioteca de widgets reutilizáveis (~3h)
  - **Agent:** `Core Dioxus Widget (Rust)`
  - **Prompt:** "Crie/evolua widgets em `crates/mobile-dioxus/src/widgets` (botão, campo, card, chip/badge, skeleton, loading/empty/error, topbar) com props tipadas, áreas de toque ≥44px, ARIA e estados disabled/loading; skill `core-dioxus-widget-rs`."
- [ ] `interface:navigation` Shell e navegação inferior com estado ativo (~2h)
  - **Agent:** `Core Dioxus Navigation (Rust)`
  - **Prompt:** "Atualize `navigation/shell.rs` e `widgets/bottom_nav.rs` para layout profissional com topbar contextual, bottom nav com indicador ativo/ícones e suporte a safe-area, mantendo rotas/guards atuais; skill `core-dioxus-navigation-rs`."

### US-065: Redesign das telas e validação visual do mobile
> Como usuário, quero telas bem hierarquizadas e com feedback claro, para usar o app em celular sem atrito.
**Bloqueada por**: US-064

- [ ] `interface:screens` Login e Perfil (~2h)
  - **Agent:** `Core Dioxus Screen (Rust)`
  - **Prompt:** "Redesenhe `LoginScreen` e `ProfileScreen` com hierarquia visual, marca, campos/erros/loading e ações claras; mantenha validações e a lista completa de mensagens; skill `core-dioxus-screen-rs`."
- [ ] `interface:screens` Home, Projetos e formulário (~4h)
  - **Agent:** `Core Dioxus Screen (Rust)`
  - **Prompt:** "Redesenhe Home, lista/detalhe de Projetos e formulário com cards de saúde, chips de status, layout mobile-first, CTA adequado, estados vazio/erro/loading e somente leitura para arquivados; preserve regras e campos atuais; skill `core-dioxus-screen-rs`."
- [ ] `interface:screens` Showcase galeria e detalhe (~3h)
  - **Agent:** `Core Dioxus Screen (Rust)`
  - **Prompt:** "Redesenhe galeria e detalhe do Showcase com cards com capa/mídia quando houver, filtros em pills, badges de trilha/status, detalhe rico (descrição/links/README) e fallbacks; preserve `1..=24` e leitura pública; skill `core-dioxus-screen-rs`."
- [ ] `test:render` Render tests, acessibilidade e regressão visual (~2h)
  - **Agent:** `Test Dioxus Unit (Rust)`
  - **Prompt:** "Atualize `crates/mobile-dioxus/tests/render_screens.rs` para cobrir classes/estados/ARIA das novas telas e widgets; rode `cargo test -p mobile-dioxus --test render_screens` e mantenha cobertura domain+application ≥95%; skill `test-dioxus-unit-rs`."
- [ ] `quality:verify` Validação no emulador/desktop e docs (~2h)
  - **Agent:** `Config AGENTS.md`
  - **Prompt:** "Rode `cargo test -p mobile-dioxus`, `cargo clippy -p mobile-dioxus --all-targets -- -D warnings`, `bash scripts/check-mobile-boundaries.sh` e valide `dx serve --platform android --features mobile` no emulador/desktop; atualize `crates/mobile-dioxus/AGENTS.md`, README e o status deste épico; skill `config-agents-md`."

> **Totais EP-109 (planejado)**: 2 stories (US-064..US-065) · **8 tasks** (apresentação mobile → testes render → validação/docs).

---

## Cobertura de RN nas tasks (RN-001..RN-009)

| RN | Regra | Story(ies) | Task(s) que garantem |
|---|---|---|---|
| RN-001 | Arquivar só Completed/Cancelled | US-021 | `domain:entity` Project + `ArchiveProjectUseCase` |
| RN-002 | Owner válido (DEC-013) | US-021 | `CreateProjectUseCase` + `UserDirectoryPort` |
| RN-003 | `Period` start≤end | US-020, US-021 | `domain:vo` Project VOs + testes |
| RN-004 | Membro único/e-mail (DEC-012) | US-022 | `domain:entity` Team + `add_member` + teste |
| RN-005 | TechTag normalizada (DEC-016) | US-020, US-023 | `domain:vo` TechTag + migration unique |
| RN-006 | Só admin gerencia usuários | US-012 | `RbacPolicy` + handler + E2E 403 |
| RN-007 | Senha nunca pura | US-010, US-011, US-013 | `PasswordHasher` + `User` + use cases |
| RN-008 | Lista completa de erros | US-001 e todos | `DomainErrors` + controllers `{errors:[...]}` |
| RN-009 | Validação por VO | US-020 e todos | VOs nos use cases |

> Cobertura RN: **9/9**. Cobertura RF: **14/14** (ver `traceability.md`).

---

## Veredito de prontidão (gate Fase 2 → Fase 3)

| Critério do gate | Situação |
|---|---|
| Backlog com EP-000 bootstrap (+docker +CI/CD +shared +SQLx +shell web) | ✅ |
| 1 épico por BC + enablers técnicos | ✅ (EP-001/002/003 + EP-004) |
| Tasks inside-out com **Agent** + **Prompt** por task | ✅ (152 tasks) |
| Web=Sim com cadeia completa `entity→usecase→repository→page→form` por BC | ✅ (US-014/027/033) |
| Mobile marcado como release futura (sem tasks no MVP) | ✅ |
| RN-001..RN-009 cobertas | ✅ (9/9) |
| RF-001..RF-014 cobertas | ✅ (14/14) |
| Fechamento de épico com test:unit/coverage/e2e/ci-verify/memory | ✅ (EP-000..EP-004) |
| DoR (T11) por story | ✅ (24/24 PRONTO — `dor.md`) |
| Nenhum código escrito antes do backlog+DoR | ✅ (apenas docs) |
| Somatório header × conteúdo | ✅ (contadores validados) |

**Veredito:** 🟢 **PRONTO para o `ddd-implementer` (Fase 3)**. O gate "sem código antes de backlog + DoR aprovados" está **atendido**. Iniciar por **EP-000** (`bootstrap-portfolio-base`), depois **EP-001 Identity** → **EP-002 Catalog** → **EP-003 Showcase** → **EP-004 Enablers**.

---

## Próximos passos (Fase 3)

1. `openspec-propose "bootstrap-portfolio-base"` → `openspec-apply-change` (EP-000).
2. Por BC: `openspec-propose "ep-XXX-<bc>"` → `openspec-apply-change` → `openspec-archive-change`.
3. Manter `backlog.md` como fonte única de tasks; registrar mudanças pós-baseline em T08/T09.
4. Mobile (R1): implementado em `ep-100-mobile-dioxus` (ver §EP-100 e `crates/mobile-dioxus/AGENTS.md`).
5. Complemento (R1): trilha Modernização Protheus implementada em `ep-106-protheus-showcase-track` (ver §EP-106, `/protheus` e `crates/mock-protheus/AGENTS.md`).
6. Complemento (MVP nº 1): precificador Mercado Livre implementado em `ep-107-ml-pricer` (ver §EP-107, `/pricing`, `docs/discovery/ml-pricer/*` e `validation.md`); PEND-009..PEND-018 confirmadas em 2026-12-31; próximo passo é archive/merge da change e uso da tela `/pricing` na operação.
7. Complemento (R1 — Showcase imersivo): implementado e arquivado em `2027-01-01-ep-108-showcase-immersive` (ver §EP-108 e `openspec/specs/showcase/spec.md`).
8. Mobile (R1 — próximo passo): design profissional do app mobile em **EP-109** (ver §EP-109); iniciar com `openspec-propose "ep-109-mobile-design"`.
