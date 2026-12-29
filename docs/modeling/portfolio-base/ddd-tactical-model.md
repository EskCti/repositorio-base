# Modelo Tático — Portfolio Hub

> Fase 1 (DDD) · Complementa `ddd-strategic-model.md`.
> Domínio canônico (VOs, entities, aggregates, invariantes, regras) fica **no backend Rust**. As seções de apresentação descrevem apenas UI (DTO espelho + use cases de UI) — **sem duplicar regra de negócio no cliente**.
> Regras de negócio em formato T05 (§7). Mapa de cobertura RN-001..RN-009 no §7.1.
> Skills Rust mapeadas por artefato no §8.

Sumário:
1. [BC-01 Catalog](#bc-01-catalog-core)
2. [BC-02 Showcase](#bc-02-showcase-supporting)
3. [BC-03 Identity](#bc-03-identity-generic)
4. [Enablers (Docs / Observability / Auth guard)](#4-enablers-docs--observability--auth-guard)
5. [Artefatos de aplicação por BC](#5-artefatos-de-aplicação-por-bc)
6. [Eventos de domínio (consolidado)](#6-eventos-de-domínio-consolidado)
7. [Regras de negócio (T05) + cobertura RN](#7-regras-de-negócio-t05--cobertura-rn)
8. [Mapeamento artefato → skill Rust](#8-mapeamento-artefato--skill-rust)

---

## BC-01 Catalog (Core)

> Subdomínio SD-01 · Módulo `crates/api/src/modules/catalog` · Aggregate roots: `Project`, `Team`, `Technology`.

### 1.1 Value Objects

| VO | Campos | Validação / Normalização | Invariante |
|---|---|---|---|
| `ProjectId` | UUID | wrapper de identidade | — |
| `ProjectName` | `String` | trim; 2..=120 chars; não vazio | nome válido |
| `ProjectDescription` | `String` (opcional) | trim; máx. 2000 chars `[suposição]` | — |
| `Period` | `start: date`, `end: date` | ambas obrigatórias | **RN-003**: `start <= end` |
| `ProjectStatus` | enum `Planned \| InProgress \| Completed \| Cancelled \| Archived` | transições controladas | **RN-001** via `can_archive()` |
| `OwnerId` | `UserId` (ref. Identity) | não vazio | **RN-002**: dono obrigatório |
| `TeamId` | UUID | wrapper | — |
| `TeamName` | `String` | trim; 2..=100 chars | nome válido |
| `MemberId` | UUID | wrapper | — |
| `MemberName` | `String` | trim; 2..=100 chars | — |
| `MemberEmail` | `String` | trim; minúsculas; formato básico `[suposição]` | usado como chave de unicidade |
| `MemberRole` | enum `Leader \| Developer \| QA \| ProductOwner \| Designer \| Other` | valor do enum | — |
| `TechId` | UUID | wrapper | — |
| `TechTag` | `String` | **trim + lowercase + colapsa espaços**; 1..=40 chars | **RN-005**: normalizado, sem duplicatas |
| `TechCategory` | enum `Language \| Framework \| Database \| Cloud \| Tool \| Other` (opcional) | valor do enum `[suposição]` | — |

> VOs retornam `DomainResult<T>` e **acumulam a lista completa de erros** (RN-008), nunca só o primeiro.

### 1.2 Entities

| Entity | Papel | Campos |
|---|---|---|
| `Project` | **Aggregate Root** | id, name, description, status, period, owner_id, archived_at (opcional), team_ids: `Set<TeamId>`, tech_ids: `Set<TechId>` |
| `Team` | **Aggregate Root** | id, name, members: `Vec<Member>` |
| `Member` | **Entity interna de `Team`** | id, name, role, email |
| `Technology` | **Aggregate Root** (aggregate pequeno) | id, tag, category |

### 1.3 Aggregates + invariantes

#### Aggregate `Project` [root]
- **Invariantes:**
  1. **RN-003** — `period.start <= period.end` (garantido por `Period`).
  2. **RN-002** — `owner_id` sempre presente e válido (validação de existência via porta ao criar/atribuir).
  3. **RN-001** — `archive()` só permitido quando `status ∈ {Completed, Cancelled}` **e** ainda não arquivado; ao arquivar, `status := Archived` e `archived_at := now`.
  4. Sem duplicatas em `team_ids`/`tech_ids` (efeito idempotente de `link_*`).
- **Comportamentos (métodos de negócio):**
  `create`, `rename`, `change_description`, `change_status(to)` (valida transição), `reschedule(period)`, `assign_owner(owner_id)`, `archive()`, `link_team(id)`, `unlink_team(id)`, `link_tech(id)`, `unlink_tech(id)`, `is_archived()`.
- **Referências a outros aggregates por ID** (TeamId, TechId) — nunca por objeto.

#### Aggregate `Team` [root] → `Member[]` interno
- **Invariantes:**
  1. **RN-004** — `Member` não duplicado na mesma equipe (unicidade por `MemberEmail`, fallback `MemberId`).
  2. Toda alteração de membros passa pela raiz (`add_member`, `remove_member`, `change_member_role`).
- **Comportamentos:** `create`, `rename`, `add_member(member)`, `remove_member(member_id)`, `change_member_role(member_id, role)`, `members()`.

#### Aggregate `Technology` [root]
- **Invariantes:**
  1. **RN-005** — `tag` sempre normalizada; unicidade global de `TechTag` garantida no repositório (índice único) + `TechTag` VO.
- **Comportamentos:** `create(tag, category)`, `rename(tag)`, `change_category`.

### 1.4 Domain Services

| Serviço | Responsabilidade | Regra |
|---|---|---|
| `ProjectLinkPolicy` | Deduplicação/limpeza de vínculos antes de persistir (idempotência) `[opcional]` | apoia RN-005 / unicidade |
| `PortfolioHealthCalculator` | Cálculo puro de agregados de saúde (por status/equipe/tecnologia) a partir de uma coleção de projetos | RF-008 (pode ser implementado como query; ver §1.6) |

> `archive()`/transições ficam na **entidade** (invariante), não em domain service. `PortfolioHealthCalculator` só existe se a agregação não for resolvida em SQL no read model — decisão de implementação (default: SQL no `HealthQuery`).

### 1.5 Domain Events (cross-context)

| Evento | Quando | Reação cross-context | Publicado? |
|---|---|---|---|
| `ProjectArchived { project_id, archived_at }` | `Project::archive()` bem-sucedido | BC-02 Showcase pode sinalizar/ocultar `ProjectRef` arquivado | **Struct no MVP** (sem bus; publicação/fila in-process no R2 — DEC-017) |
| `ProjectStatusChanged { project_id, from, to }` | mudança de status | dashboard/Showcase podem reagir | Opcional (in-process) |

> Eventos internos (ex.: `ProjectRenamed`) **não** são publicados. Sem reação cross-context clara → não modelar como evento (guardrail da skill).

### 1.6 Repository Ports

| Porta | Tipo | Operações |
|---|---|---|
| `ProjectRepository` | escrita (aggregate `Project`) | `save`, `find_by_id`, `delete`, `exists` |
| `TeamRepository` | escrita (aggregate `Team`) | `save`, `find_by_id`, `delete`, `exists` |
| `TechnologyRepository` | escrita (aggregate `Technology`) | `save`, `find_by_id`, `find_by_tag`, `delete` |
| `ProjectQuery` | **CQRS leitura** | `list(filter: ProjectFilter, page: Page) -> Page<ProjectSummary>`, `find_detail(id)` |
| `TeamQuery` | CQRS leitura | `list(page) -> Page<TeamSummary>`, `find_detail(id)` |
| `TechnologyQuery` | CQRS leitura | `list(page) -> Page<TechSummary>` |
| `HealthQuery` | CQRS leitura | `totals_by_status()`, `totals_by_team()`, `totals_by_technology()` (RF-008) |
| `UserDirectoryPort` | porta para BC-03 Identity | `user_exists(user_id) -> bool` (valida RN-002) |

> Um repository por **aggregate root**. Retorna entidades de domínio, nunca rows/DTO. Queries retornam DTOs de leitura.

### 1.7 Superfícies de entrega

| API REST | Web admin | Mobile |
|---|---|---|
| **Sim** | **Sim** (Leptos SSR) | **Sim — fase posterior** (Dioxus) |

### 1.8 Apresentação — Web admin (Leptos SSR)

| Tela / rota | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `/` | equipe | ver dashboard de saúde | `GET /api/health-dashboard` | Não |
| `/projects` | equipe | listar/filtrar/paginar | `GET /api/projects?status=&team=&tech=&page=` | Não |
| `/projects/new` | equipe | criar projeto | `POST /api/projects` | Sim |
| `/projects/{id}` | equipe | detalhe + vínculos | `GET /api/projects/{id}` | Não |
| `/projects/{id}/edit` | equipe | editar/arquivar | `PUT /api/projects/{id}`, `POST /api/projects/{id}/archive`, `POST/DELETE /api/projects/{id}/teams|techs` | Sim |
| `/teams` | equipe | listar equipes | `GET /api/teams` | Não |
| `/teams/new` | equipe | criar equipe + membros | `POST /api/teams` | Sim |
| `/teams/{id}/edit` | equipe | editar equipe/membros | `PUT /api/teams/{id}` | Sim |
| `/technologies` | equipe | listar/criar tech tags | `GET/POST /api/technologies` | Sim |

**Navegação e shell**
- Menu: "Dashboard", "Projetos", "Equipes", "Tecnologias", "Showcase" (este do BC-02). Visível só com sessão ativa.
- Guard: rotas privadas exigem token válido; sem token → redirect `/login` (Identity).

**Estado e erros**
- Token em `AuthSession` (store global); exibir **lista completa** de erros de `DomainErrors`/HTTP 4xx no formulário (RN-008).

**Entidades de apresentação (cliente) — DTO espelho**
| Entidade UI | Campos principais | Origem |
|---|---|---|
| `ProjectSummary` | id, name, status, period, ownerName, teams[], techs[] | `GET /api/projects` |
| `ProjectForm` | name, description, status, start, end, ownerId, teamIds[], techIds[] | `GET /api/projects/{id}` |
| `TeamSummary` / `TeamForm` | id, name, members[{name, role, email}] | `/api/teams` |
| `TechTagItem` / `TechForm` | id, tag, category | `/api/technologies` |
| `HealthDashboard` | byStatus{}, byTeam[], byTechnology[] | `GET /api/health-dashboard` |

**Use cases de apresentação**
| Use case UI | Repository (HTTP) | Observação |
|---|---|---|
| `ListProjectsUseCase` | `IProjectApi` | filtros/paginação no query string |
| `SaveProjectUseCase` | `IProjectApi` | validação mínima; regra real no backend |
| `ArchiveProjectUseCase` | `IProjectApi` | só habilitar botão se status Completed/Cancelled |
| `GetHealthDashboardUseCase` | `IHealthApi` | — |
| `ListTeamsUseCase` / `SaveTeamUseCase` | `ITeamApi` | — |
| `ListTechnologiesUseCase` / `SaveTechnologyUseCase` | `ITechnologyApi` | — |

### 1.9 Apresentação — Mobile (Dioxus — fase posterior)

| Tela | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `HomeScreen` | equipe | ver resumo de saúde | `GET /api/health-dashboard` | Não |
| `ProjectsListScreen` | equipe | listar/filtrar | `GET /api/projects` | Não |
| `ProjectDetailScreen` | equipe | detalhe | `GET /api/projects/{id}` | Não |
| `ProjectFormScreen` | equipe | criar/editar | `POST/PUT /api/projects` | Sim |

**Navegação:** drawer/bottom-nav "Portfólio"; deep link `portfolio://projects/{id}` `[suposição]`. **Estado:** `ProjectsUiState { loading, data, error }`. **Use cases UI:** `ListProjectsUseCase`, `LoadProjectUseCase`, `SaveProjectUseCase` (reutilizam `backend-dioxus-api-client-rs` + `core-dioxus-state-rs`).

---

## BC-02 Showcase (Supporting)

> Subdomínio SD-02 · Módulo `crates/api/src/modules/showcase` · Aggregate root: `ShowcaseEntry` · Capability de trilha (EP-106): `ProtheusTrackCatalog` + `ProtheusTrackProofPort`.

### 2.1 Value Objects

| VO | Campos | Validação / Normalização | Invariante |
|---|---|---|---|
| `ShowcaseEntryId` | UUID | wrapper | — |
| `IdeaNumber` | `u8` | 1..=24 (20 ideias + trilha Protheus) | único por dataset |
| `ShowcaseTrack` | enum `Portfolio \| Protheus` | parse leniente; default `Portfolio` | coerente com `idea_number` (`1..=20`/`21..=24`); imutável |
| `IdeaTitle` | `String` | trim; 2..=120 | — |
| `IdeaSummary` | `String` | trim; máx. 500 `[suposição]` | — |
| `ReleaseTag` | enum `Mvp \| R1 \| R2 \| R3 \| R4` | valor do enum | — |
| `ShowcaseStatus` | enum `Planned \| InProgress \| Done` | valor do enum | — |
| `DemoLink` | `Url` (opcional) | URL válida http(s) | — |
| `ReadmeMarkdown` | `String` | não vazio quando `Done` | RN (Sup-01) |
| `ProjectRef` | `Option<ProjectId>` | ID existente no Catalog (valida por porta) | vínculo válido |
| `TrackTitle`/`TrackProblem`/`TrackMethodSkill`/`TrackProof` | `String` | trim; não vazio; máx. 120/1000/120/1000 | conteúdo curado da trilha (EP-106) |

### 2.2 Entities / Aggregate

#### Aggregate `ShowcaseEntry` [root]
- **Campos:** id, idea_number, title, summary, status, release, track, demo_link (opt), readme_md, project_ref (opt).
- **Invariantes:**
  1. `idea_number` único (garantido por índice único no repositório + checagem) no intervalo `1..=24`.
  2. `track` coerente (`Portfolio` ⇔ `1..=20`, `Protheus` ⇔ `21..=24`) e imutável após criação/seed.
  3. **DEC-014** — `status == Done` ⇒ `readme_md` não vazio e `demo_link` presente.
  4. `project_ref`, quando presente, deve referenciar um `Project` existente (validado via `ProjectLookupPort`).
- **Comportamentos:** `create(..., track)`, `update_content`, `change_status(to)`, `link_project(project_id)`, `unlink_project`, `publish()` (→ `Done`, valida DEC-014).

#### Aggregate/Read model `ProtheusTrack` (EP-106)
- **`ProtheusTrackStep`** [curado] — `idea_number` (21..=24), `title`, `problem`, `method` (skills Protheus), `proof`; `ProtheusTrackCatalog` exige exatamente 4 passos únicos e ordenados `21..24`.
- **`ProtheusProofSnapshot`** — `ProtheusProofStatus` (`Available`/`Unavailable`), `ProtheusProofContract` (status/contagem de pedidos/clientes + amostra), `ProtheusProofIdempotency` (`201→200`, mesmo recurso), `ProtheusProofFiscalError` (`422` + erros) e `errors`; `Unavailable` nunca é 5xx.
- **`GetProtheusTrackQuery`** — compõe o catálogo embutido (`seed/protheus_track.json`) + entradas `21..24` do Showcase (título/status, fallback para o título do catálogo) + prova viva via porta; expõe `steps` e `proof`.

### 2.3 Domain Services

| Serviço | Responsabilidade |
|---|---|
| `ShowcaseSeedPolicy` | Valida o dataset de seed (24 entradas, nº único 1..24, releases e trilhas válidas/coerentes) antes de popular `[opcional]` |
| `ProtheusTrackCatalog` | Valida o dataset curado da trilha (4 passos `21..24` ordenados, método não vazio) |

### 2.4 Domain Events

| Evento | Reação cross-context |
|---|---|
| `ShowcaseEntryPublished { entry_id, project_ref }` | Nenhuma reação obrigatória no MVP (evento interno/observabilidade). Opcional: Catalog marcar projeto como "case". |

> Sem reação cross-context **clara** no MVP → tratado como evento **interno**, não publicado em broker.

### 2.5 Repository Ports

| Porta | Tipo | Operações |
|---|---|---|
| `ShowcaseEntryRepository` | escrita | `save`, `find_by_id`, `find_by_idea_number`, `delete`, `bulk_upsert_seed` |
| `ShowcaseQuery` | CQRS leitura | `list(filter release/status/track, page) -> Page<ShowcaseCard>`, `find_detail(idea_number)` (1..=24) |
| `ProjectLookupPort` | porta para Catalog | `project_exists(id) -> bool` (valida `ProjectRef`) |
| `ProtheusTrackProofPort` | porta ACL (mock Protheus) | `fetch_proof() -> DomainResult<ProtheusProofSnapshot>` (contrato/idempotência/erro fiscal; `Unavailable` em falha) |

### 2.6 Superfícies de entrega

| API REST | Web admin | Mobile |
|---|---|---|
| **Sim** | **Sim** (Leptos SSR) | **Sim — fase posterior** (Dioxus, leitura) |

### 2.7 Apresentação — Web admin (Leptos SSR)

| Tela / rota | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `/showcase` | recrutador/CTO/cliente (público) | galeria das 24 entradas por release/status/trilha | `GET /api/showcase` (`track` opcional) | Não |
| `/showcase/{idea}` | público | detalhe + README "Por que esta arquitetura?" + trilha + link | `GET /api/showcase/{idea}` (1..=24) | Não |
| `/showcase/{idea}/edit` | equipe/admin | editar status/link/README (trilha imutável) | `PUT /api/showcase/{idea}` | Sim |
| `/protheus` | público | trilha Modernização Protheus: 4 passos problema → método → prova + prova viva | `GET /api/protheus-track` | Não |

**Navegação e shell**
- Itens de menu "Showcase" e "Trilha Protheus" (públicos). Rota de leitura **sem** exigir login; edição exige sessão (`member`/`admin`).
- Filtro por release (MVP, R1..R4), status (Planejado/Em andamento/Concluído) e trilha (`Portfolio`/`Protheus`).

**Entidades de apresentação (cliente)**
| Entidade UI | Campos | Origem |
|---|---|---|
| `ShowcaseCard` | ideaNumber, title, status, release, track, demoLink | `GET /api/showcase` |
| `ShowcaseDetail` | card + summary + readmeMd + track + projectRef | `GET /api/showcase/{idea}` |
| `ShowcaseForm` | status, demoLink, readmeMd | `GET/PUT /api/showcase/{idea}` |
| `ProtheusTrack` | steps (ideaNumber, title, problem, method, proof, showcasePath/status), proof (status/contract/idempotency/fiscalError/errors) | `GET /api/protheus-track` |

**Use cases de apresentação**
| Use case UI | Repository (HTTP) |
|---|---|
| `ListShowcaseUseCase` | `IShowcaseApi` |
| `GetShowcaseEntryUseCase` | `IShowcaseApi` |
| `UpdateShowcaseEntryUseCase` | `IShowcaseApi` |
| `GetProtheusTrackUseCase` | `IProtheusTrackApi` |

### 2.8 Apresentação — Mobile (Dioxus — fase posterior)

| Tela | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `ShowcaseGalleryScreen` | público | galeria (24 entradas paginadas) | `GET /api/showcase` | Não |
| `ShowcaseDetailScreen` | público | detalhe + README + trilha (`1..=24`) | `GET /api/showcase/{idea}` | Não |

**Navegação:** aba "Showcase"; deep link `portfolio://showcase/{idea}` `[suposição]`. **Use cases UI:** `ListShowcaseUseCase`, `GetShowcaseEntryUseCase`. A trilha não tem tela dedicada no mobile no MVP (apenas as entradas `21..24` no Showcase).

---

## BC-03 Identity (Generic)

> Subdomínio SD-03 · Módulo `crates/api/src/modules/identity` · Aggregate root: `User`.
> **Não existe skill `config-auth-rs`** — implementar com `core-*-rs` + `backend-controller-rs` (ver DEC-003).

### 3.1 Value Objects

| VO | Campos | Validação / Normalização | Invariante |
|---|---|---|---|
| `UserId` | UUID | wrapper | — |
| `UserName` | `String` | trim; 2..=100 | — |
| `Email` | `String` | trim; minúsculas; formato válido; único | login único |
| `RawPassword` | `String` | comprimento mínimo `[suposição: 8+]`; **nunca persistido** | RN-007 |
| `PasswordHash` | `String` (opaque) | produzido pela porta `PasswordHasher` | RN-007: só hash é persistido |
| `Role` | enum `Admin \| Member` | valor do enum | **RN-006** |
| `UserStatus` | enum `Active \| Inactive` | valor do enum | — |

### 3.2 Entities / Aggregate

#### Aggregate `User` [root]
- **Campos:** id, name, email, password_hash, role, status, created_at.
- **Invariantes:**
  1. **RN-007** — nunca guardar `RawPassword`; só `PasswordHash`.
  2. **RN-006** — criação/edição de usuários e troca de `Role` é permitida **apenas a Admin** (aplicada na camada de aplicação/autorização; a entidade apenas expõe `assign_role`).
  3. `Email` único (índice no repositório).
- **Comportamentos:** `register(name, email, raw_password, hasher)`, `change_password(raw, hasher)`, `assign_role(role)`, `deactivate()`, `activate()`.

### 3.3 Domain Services / Ports

| Artefato | Tipo | Responsabilidade |
|---|---|---|
| `PasswordHasher` | **Porta (trait) de domínio** | `hash(raw) -> PasswordHash`, `verify(raw, hash) -> bool` (impl. Argon2/bcrypt na infra) |
| `TokenIssuer` | **Porta (trait) de domínio** | `issue(user) -> Jwt`, `validate(token) -> Claims` (impl. JWT na infra) |
| `RbacPolicy` | **Domain Service** | `can(role, action) -> bool` (RN-006); puro, sem I/O |

> Hash e JWT são **infraestrutura atrás de porta**. O domínio não conhece crate de criptografia nem formatos de token.

### 3.4 Domain Events

| Evento | Reação |
|---|---|
| `UserRegistered { user_id, role }` | Boas-vindas (futuro); sem consumidor no MVP |
| `RoleChanged { user_id, from, to }` | Auditoria (futuro) |

> Ambos **internos** no MVP (sem broker). Mantidos para auditoria/observabilidade.

### 3.5 Repository Ports

| Porta | Tipo | Operações |
|---|---|---|
| `UserRepository` | escrita | `save`, `find_by_id`, `find_by_email`, `exists_by_email`, `delete` |
| `UserQuery` | CQRS leitura | `list(page) -> Page<UserSummary>`, `find_summary(id)` |
| `UserDirectoryPort` (implementação) | porta consumida pelo Catalog | `user_exists(id)`, `get_summary(id)` |

### 3.6 Superfícies de entrega

| API REST | Web admin | Mobile |
|---|---|---|
| **Sim** | **Sim** (Leptos SSR) | **Sim — fase posterior** (Dioxus, login/perfil) |

### 3.7 Apresentação — Web admin (Leptos SSR)

| Tela / rota | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `/login` | operador | autenticar | `POST /api/auth/login` | Sim |
| `/logout` | operador | encerrar sessão | `POST /api/auth/logout` | Não |
| `/users` | admin | listar usuários | `GET /api/users` | Não |
| `/users/new` | admin | criar usuário | `POST /api/users` | Sim |
| `/users/{id}/role` | admin | alterar role | `PUT /api/users/{id}/role` | Sim |
| `/profile` | usuário | ver/editar perfil | `GET/PUT /api/me` | Sim |
| `/profile/password` | usuário | trocar senha | `PUT /api/me/password` | Sim |

**Navegação e shell**
- Guard: rotas privadas exigem `AuthSession`; `/users*` exige `role == admin` (senão 403/redirect).
- Menu: "Usuários" visível só para `admin`; "Perfil" sempre para sessão ativa.

**Entidades de apresentação (cliente)**
| Entidade UI | Campos | Origem |
|---|---|---|
| `AuthSession` | token, userId, name, role | login response |
| `LoginForm` | email, password | — |
| `UserSummary` / `UserForm` | id, name, email, role, status | `/api/users` |
| `ProfileForm` | name, email | `/api/me` |
| `ChangePasswordForm` | currentPassword, newPassword | — |

**Use cases de apresentação**
| Use case UI | Repository (HTTP) |
|---|---|
| `LoginUseCase` / `LogoutUseCase` | `IAuthApi` |
| `ListUsersUseCase` / `CreateUserUseCase` | `IUserApi` |
| `AssignRoleUseCase` | `IUserApi` |
| `LoadProfileUseCase` / `UpdateProfileUseCase` / `ChangePasswordUseCase` | `IProfileApi` |

### 3.8 Apresentação — Mobile (Dioxus — fase posterior)

| Tela | Persona | Ação principal | Endpoints API | Formulário? |
|---|---|---|---|---|
| `LoginScreen` | usuário | autenticar | `POST /api/auth/login` | Sim |
| `ProfileScreen` | usuário | ver/editar perfil | `GET/PUT /api/me` | Parcial |

**Navegação:** fluxo inicial = login; guard global de rota; token em `AuthStore` (`core-dioxus-state-rs`). **Use cases UI:** `LoginUseCase`, `LoadProfileUseCase`, `UpdateProfileUseCase`.

---

## 4. Enablers (Docs / Observability / Auth guard)

> **Não são Bounded Contexts** (sem linguagem/regra de negócio própria). Ver DEC-004.

### 4.1 OpenAPI (utoipa) — `api-docs-rs`
- **Onde vive:** transversal em `crates/api`. Cada DTO das camadas de aplicação/interface recebe `#[derive(ToSchema)]`; cada handler recebe `#[utoipa::path(...)]`.
- **Endpoint:** `/docs` (Swagger UI) exposto pelo agregador de schemas da API.
- **Sem modelo de domínio.** Os DTOs pertencem aos BCs; o enabler apenas publica.

### 4.2 Observability — `config-cicd-rs` + middleware
- **Onde vive:** `crates/api` (módulo `telemetry`): `/health`, `/metrics` (Prometheus), tracing OTel em 100% das rotas (RNF-008).
- **Sem modelo de domínio.** Camada transversal, sem estado de negócio.

### 4.3 Auth guard (borda)
- Middleware `tower` que valida JWT (via `TokenIssuer::validate`) e injeta `Claims { sub, role }` no request.
- Aplicado a rotas privadas de Catalog/Showcase/Identity; leitura pública do Showcase é liberada.
- RBAC (`admin` nas rotas de usuários) é checado no handler/use case, usando `RbacPolicy` — **nunca** no cliente.

---

## 5. Artefatos de aplicação por BC

> Camada Application (`core-use-case-rs`, `core-dto-rs`, `core-query-cqrs-rs`). Sem lógica de domínio aqui — apenas orquestração, transação e mapeamento.

### 5.1 Catalog — use cases / DTOs / queries

| Artefato | Tipo | Descrição |
|---|---|---|
| `CreateProjectUseCase` | Use case | valida owner via `UserDirectoryPort`; cria `Project`; salva |
| `UpdateProjectUseCase` | Use case | edita nome/descrição/período/status |
| `ArchiveProjectUseCase` | Use case | chama `Project::archive()` (RN-001); publica `ProjectArchived` |
| `LinkProjectTeamUseCase` / `LinkProjectTechnologyUseCase` | Use case | vínculos N:N por ID |
| `CreateTeamUseCase` / `AddMemberUseCase` | Use case | regras de equipe/membros (RN-004) |
| `CreateTechnologyUseCase` | Use case | normaliza tag (RN-005) |
| `ProjectInDTO` / `ProjectOutDTO` / `ProjectFilter` / `Page<T>` | DTO | contratos de entrada/saída/paginação |
| `TeamInDTO`/`TeamOutDTO`, `MemberInDTO`, `TechnologyInDTO`/`OutDTO` | DTO | contratos |
| `ListProjectsQuery` | Query CQRS | filtro por status/equipe/tech + paginação (RF-007) |
| `GetHealthDashboardQuery` | Query CQRS | agregações (RF-008) |

### 5.2 Showcase — use cases / DTOs / queries

| Artefato | Tipo | Descrição |
|---|---|---|
| `SeedShowcaseUseCase` | Use case | carrega `seed/ideas.json` (20 entradas) e faz upsert idempotente |
| `UpdateShowcaseEntryUseCase` | Use case | edita status/link/README; valida Sup-01; `ProjectRef` via `ProjectLookupPort` |
| `ShowcaseEntryInDTO` / `ShowcaseEntryOutDTO` / `ShowcaseCardDTO` | DTO | contratos |
| `ListShowcaseQuery` / `GetShowcaseEntryQuery` | Query CQRS | leitura por release/status (RF-009) |

### 5.3 Identity — use cases / DTOs / queries

| Artefato | Tipo | Descrição |
|---|---|---|
| `RegisterUserUseCase` | Use case | hashing via `PasswordHasher`; RN-007 |
| `LoginUseCase` | Use case | verifica hash; emite JWT via `TokenIssuer` (RF-010) |
| `CreateUserUseCase` / `AssignRoleUseCase` | Use case | **admin only** (RN-006) |
| `ChangePasswordUseCase` | Use case | troca com hashing |
| `RegisterInDTO` / `LoginInDTO` / `AuthTokenOutDTO` / `UserOutDTO` / `RoleInDTO` | DTO | contratos |
| `ListUsersQuery` / `GetProfileQuery` | Query CQRS | leitura |

---

## 6. Eventos de domínio (consolidado)

| Evento | BC | Publicado | Consumidor no MVP | Observação |
|---|---|---|---|---|
| `ProjectArchived` | Catalog | Sim (in-process) | Showcase (opcional) | único evento cross-context do MVP |
| `ProjectStatusChanged` | Catalog | Opcional | dashboards | auditoria/observabilidade |
| `ShowcaseEntryPublished` | Showcase | Interno | — | auditoria |
| `UserRegistered` | Identity | Interno | — | auditoria |
| `RoleChanged` | Identity | Interno | — | auditoria |

> Broker (Kafka/RabbitMQ) só no R2 (EP-202). No MVP, eventos cross-context via **bus in-process** (canal em memória) ou chamada direta de porta.

---

## 7. Regras de negócio (T05) + cobertura RN

### T05 — Registros de Regra de Negócio

| ID | Nome | Descrição | Aplicação | Requisitos relacionados | Validador |
|---|---|---|---|---|---|
| **RN-001** | Arquivamento condicionado | Projeto só pode ser arquivado se `status ∈ {Completed, Cancelled}` | `Project::archive()`; `ArchiveProjectUseCase` | RF-003 | dono do portfólio |
| **RN-002** | Dono obrigatório | Todo projeto tem `owner` válido (existente em Identity) | `OwnerId` + `UserDirectoryPort` no `CreateProjectUseCase`/`assign_owner` | RF-003 | integridade |
| **RN-003** | Período coerente | `start <= end` | `Period` VO | RF-003 | invariante de domínio |
| **RN-004** | Membro único na equipe | Nenhum membro duplicado na mesma equipe (por e-mail/id) | `Team::add_member` | RF-004 | unicidade |
| **RN-005** | Tech tag normalizada | `trim` + lowercase + sem duplicatas; unicidade global | `TechTag` VO + índice único em `Technology` | RF-005 | consistência |
| **RN-006** | RBAC de usuários | Só `admin` cria/edita usuários e altera roles | `RbacPolicy` + guard de handler | RF-011 | segurança |
| **RN-007** | Senha nunca em texto puro | Persistir apenas `PasswordHash` (Argon2/bcrypt) | `PasswordHasher` port; `User` | RF-010 / RNF-005 | segurança |
| **RN-008** | Erros completos | Retornar a **lista completa** de `DomainErrors` | `DomainResult` + mapeamento HTTP no controller | RNF/estilo | padrão do repo |
| **RN-009** | Validação por VO | Toda entrada validada por VOs antes de persistir | Todos os use cases | DDD | arquitetura |

### 7.1 Mapa de cobertura RN → artefato

| RN | BC | Onde é garantida (domínio) | Teste |
|---|---|---|---|
| RN-001 | Catalog | `Project::archive()` | unit `core-entity-rs` / `test-unit-rs` |
| RN-002 | Catalog | `OwnerId` + `CreateProjectUseCase` + `UserDirectoryPort` | unit use case + integração |
| RN-003 | Catalog | `Period` VO | unit VO |
| RN-004 | Catalog | `Team::add_member` | unit entity |
| RN-005 | Catalog | `TechTag` VO + índice único | unit VO + migration |
| RN-006 | Identity | `RbacPolicy` + guard | unit service + E2E 403 |
| RN-007 | Identity | `PasswordHasher` port + `User` | unit + E2E |
| RN-008 | Todos | `DomainResult` / `DomainErrors` | unit + contrato |
| RN-009 | Todos | VOs na criação | unit |

---

## 8. Mapeamento artefato → skill Rust

> Stack Rust — mapeamento canônico (skills-standards §11). Um artefato DDD → uma skill.

| Artefato DDD | Skill Rust |
|---|---|
| Bounded Context / módulo | `config-new-module-rs` |
| Shared kernel (`DomainResult`, `Entity`, `VO`, `UseCase`) | `config-shared-core-rs` |
| Value Object (Catalog/Showcase/Identity) | `core-value-object-rs` |
| Entity / Aggregate | `core-entity-rs` |
| Domain Service (`RbacPolicy`, `PortfolioHealthCalculator`) | `core-domain-service-rs` |
| Repository port (`ProjectRepository`…) | `core-repository-rs` |
| DTO (`ProjectInDTO`, `AuthTokenOutDTO`…) | `core-dto-rs` |
| Use Case (`CreateProjectUseCase`…) | `core-use-case-rs` |
| Query CQRS (`ListProjectsQuery`, `HealthQuery`…) | `core-query-cqrs-rs` |
| Persistence adapter (sqlx) | `backend-data-rs` |
| Migration (sqlx) | `config-sqlx-rs` |
| Controller Axum | `backend-controller-rs` |
| OpenAPI/utoipa | `api-docs-rs` |
| Web admin — entity/ui | `frontend-entity-leptos` |
| Web admin — repository HTTP | `frontend-repository-leptos` |
| Web admin — use case UI | `frontend-usecase-leptos` |
| Web admin — página/listagem | `frontend-page-leptos` |
| Web admin — formulário | `frontend-form-leptos` |
| Web admin — shell/layout | `config-shared-web-leptos` |
| Mobile — screen | `core-dioxus-screen-rs` |
| Mobile — widget | `core-dioxus-widget-rs` |
| Mobile — navegação/guards | `core-dioxus-navigation-rs` |
| Mobile — estado (AuthStore) | `core-dioxus-state-rs` |
| Mobile — native access | `core-dioxus-native-access-rs` |
| Mobile — API client | `backend-dioxus-api-client-rs` |
| Testes unit domain/app | `test-unit-rs` |
| Testes E2E | `test-e2e-rs` |
| Testes mobile unit/E2E | `test-dioxus-unit-rs` / `test-dioxus-e2e-rs` |
| Docker / CI / CI mobile | `config-docker-rs` / `config-cicd-rs` / `config-dioxus-cicd-rs` |
| Bootstrap projeto/fullstack | `config-project-rs` / `config-fullstack-rust-rs` |

> **Não duplicar tático no cliente:** as entidades de apresentação (§1.8/§2.7/§3.7) são DTO espelho; a regra pesada (RN-001..RN-009) permanece no backend.
