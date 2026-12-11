# User Stories — Portfolio Hub (MVP)

**Baseado em**: `docs/discovery/portfolio-base/requirements.md` (RF-001..RF-014, RN-001..RN-009) + `docs/modeling/portfolio-base/ddd-tactical-model.md`
**Perfil de entrega**: `docs/planning/portfolio-base/delivery-profile.md`
**Data**: 2026-12-11
**Formato**: T04 (Como/quero/para + Given/When/Then) · Fibonacci (1,2,3,5,8,13) · MoSCoW
**Superfícies**: API + Web admin (Leptos) no MVP; Mobile (Dioxus) = **release futura (R1)**.
**Total**: 24 stories

> Convenção de IDs: `US-0xx` = Bootstrap (EP-000) · `US-1xx` = Identity (EP-001) · `US-2xx` = Catalog (EP-002) · `US-3xx` = Showcase (EP-003) · `US-4xx` = Enablers (EP-004).
> `Bloqueada por` é um **grafo** (IDs ou `Nenhuma`). Personas conforme `stakeholders.md`: **dono** (Edson), **equipe**, **admin**, **recrutador/CTO**, **público**, **desenvolvedor**.

---

## EP-000 — Bootstrap e Infraestrutura [TECH]

### US-000: Scaffold do workspace Cargo + `/health`

**Épico**: EP-000
**Como** desenvolvedor, **quero** o workspace Cargo (`shared-kernel`, `api`, `web-leptos`) com um endpoint `GET /health`, **para que** a base do projeto suba e sirva de fundação para todos os BCs.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-001, RNF-002
**Bloqueada por**: Nenhuma (pode começar)

**Critérios de Aceite**:
- [ ] Dado o repositório limpo, quando executo `cargo build`, então o workspace compila com os crates `shared-kernel`, `api` e `web-leptos`.
- [ ] Dado o serviço `api` no ar, quando faço `GET /health`, então recebo `200 OK` em p95 < 20 ms (RNF-002).
- [ ] Dado o `web-leptos`, quando acesso a raiz, então o shell (sidebar/topbar/rodapé) renderiza em SSR.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| shell `/` | equipe | ver shell vazio | — | Não |

**Navegação**: sidebar com itens (Dashboard, Projetos, Equipes, Tecnologias, Showcase), topbar, rodapé; sem guard ainda (guard entra em US-014).
**Entidades / use cases UI**: `AppShell` (layout) — sem regra de negócio.

**Telas e fluxos (mobile)** — *release futura (R1)*: `HomeScreen` placeholder; sem tasks no MVP.

---

### US-001: Shared Kernel (`DomainResult`, `DomainErrors`, `Entity`, `ValueObject`, `UseCase`)

**Épico**: EP-000
**Como** desenvolvedor, **quero** um kernel compartilhado com `DomainResult<T> = Result<T, DomainErrors>` e traits base, **para que** todos os BCs acumulem a **lista completa** de erros e sigam a mesma fundação.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RN-008, RN-009, RNF-011
**Bloqueada por**: US-000

**Critérios de Aceite**:
- [ ] Dado um VO em construção, quando múltiplas violações ocorrem, então `DomainErrors` retorna **todos** os erros (não só o primeiro) — RN-008.
- [ ] Dado o domínio, quando inspeciono dependências, então `shared-kernel` não depende de infra (0 violações de camada) — RNF-011.
- [ ] Dado um use case, quando implementado, então usa o trait `UseCase` e retorna `DomainResult`.

**Telas e fluxos (web)**: N/A (kernel puro).
**Telas e fluxos (mobile)**: N/A.

---

### US-002: Ambiente dev/prod (docker-compose + Docker multi-stage + mock Protheus)

**Épico**: EP-000
**Como** desenvolvedor, **quero** `docker compose up` subindo Postgres + Redis + mock Protheus e uma imagem de produção enxuta, **para que** o onboarding seja reprodutível e o mock sirva às demos sem credenciais reais.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-001, RF-014, RNF-012, RNF-014
**Bloqueada por**: US-000

**Critérios de Aceite**:
- [ ] Dado um ambiente limpo, quando executo `docker compose up`, então Postgres, Redis e `mock-protheus` sobem e `/health` = 200 (RNF-014).
- [ ] Dado o `crates/mock-protheus`, quando chamo `GET /mock/protheus/pedidos` e `GET /mock/protheus/clientes`, então retornam dados simulados.
- [ ] Dado o Dockerfile de produção, quando construo a imagem, então ela é multi-stage (build + runtime enxuto) e não contém segredos (RNF-012).

**Telas e fluxos (web)**: N/A (infra).
**Telas e fluxos (mobile)**: N/A.

---

### US-003: CI/CD GitHub Actions (fmt, clippy, test, coverage, build, memory-check)

**Épico**: EP-000
**Como** dono, **quero** um pipeline de CI/CD com qualidade automatizada, **para que** cada PR chegue verde e o deploy seja reprodutível.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-002, RNF-009, RNF-010, RNF-015
**Bloqueada por**: US-000, US-001

**Critérios de Aceite**:
- [ ] Dado um PR, quando o pipeline roda, então executa `fmt`, `clippy -D warnings`, `test` e `coverage` (RNF-010, RNF-009).
- [ ] Dado um PR com cobertura < 95% em domain+app, quando o job de cobertura roda, então o pipeline falha.
- [ ] Dado `main`, quando há push, então builda a imagem Docker de produção.
- [ ] Dado o job `memory-check`, quando executado no fechamento de épico, então sinaliza vazamentos críticos (RNF-015) `[suposição: cron/schedule]`.

**Telas e fluxos (web)**: N/A.
**Telas e fluxos (mobile)**: N/A.

---

### US-004: SQLx + migrations por módulo + `AGENTS.md`

**Épico**: EP-000
**Como** desenvolvedor, **quero** Postgres conectado via `sqlx` com migrations por módulo e `AGENTS.md` na raiz e por crate, **para que** cada BC tenha schema próprio e a documentação para agentes esteja pronta.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-001, RNF-006
**Bloqueada por**: US-000, US-002

**Critérios de Aceite**:
- [ ] Dado o `AppState`, quando inicializo a API, então o `PgPool` é injetado e migrations aplicam no boot.
- [ ] Dado um módulo novo, quando adiciono migration, então o schema fica sob ownership do módulo (sem cross-BC join).
- [ ] Dado o repositório, quando listo arquivos, então existe `AGENTS.md` na raiz e por crate com stack/comandos.

**Telas e fluxos (web)**: N/A.
**Telas e fluxos (mobile)**: N/A.

---

### Fechamento EP-000

> Tasks de fechamento são listadas no `backlog.md` (US-003/US-004 + bloco de fechamento). Gate: `cargo test -p shared-kernel` + `/health` verde + CI inicial.

---

## EP-001 — Identity (BC-03, Generic)

### US-010: Registro de usuário com senha em hash

**Épico**: EP-001
**Como** operador, **quero** registrar usuários com e-mail único e senha convertida em hash, **para que** o acesso ao sistema seja seguro desde o início.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-010, RN-007, RN-009
**Bloqueada por**: US-001, US-004

**Critérios de Aceite**:
- [ ] Dado nome, e-mail e senha válidos, quando registro, então o usuário é persistido com `PasswordHash` (nenhum texto puro no banco) — RN-007.
- [ ] Dado um e-mail já existente, quando registro de novo, então recebo a **lista** de `DomainErrors` com `email já existe` — RN-008/RN-009.
- [ ] Dado uma senha abaixo do mínimo, quando registro, então retorna erro de `RawPassword` sem persistir.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/users/new` | admin | criar usuário | `POST /api/users` | Sim |

**Navegação**: item "Usuários" do shell, visível só para `admin` (guard de US-014).
**Entidades / use cases UI**: `UserForm` → `CreateUserUseCase` via `IUserApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: sem tela de registro no MVP (registro é admin-only via web).

---

### US-011: Login e emissão de JWT

**Épico**: EP-001
**Como** operador, **quero** autenticar com e-mail/senha e receber um JWT, **para que** eu acesse as rotas protegidas.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-010, RN-007, RNF-004
**Bloqueada por**: US-010

**Critérios de Aceite**:
- [ ] Dado credenciais corretas, quando faço login, então recebo um JWT com claims `sub`, `role`, `exp` (DEC-010).
- [ ] Dado credenciais inválidas, quando faço login, então recebo `401` sem revelar qual campo falhou.
- [ ] Dado um token válido, quando acesso rota protegida, então o guard de borda injeta `Claims` (RNF-004).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/login` | operador | autenticar | `POST /api/auth/login` | Sim |
| `/logout` | operador | encerrar sessão | `POST /api/auth/logout` | Não |

**Navegação**: sem token → redirect `/login`; sessão ativa guarda `AuthSession` (token/userId/role) em store global.
**Entidades / use cases UI**: `AuthSession`/`LoginForm` → `LoginUseCase`/`LogoutUseCase` via `IAuthApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `LoginScreen` (login) com `AuthStore`.

---

### US-012: RBAC — admin gerencia usuários e roles

**Épico**: EP-001
**Como** admin, **quero** listar usuários e alterar roles, **para que** o controle de acesso seja governado.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-011, RN-006
**Bloqueada por**: US-011

**Critérios de Aceite**:
- [ ] Dado um `admin` autenticado, quando listo/altero roles, então a operação é permitida.
- [ ] Dado um `member` autenticado, quando tento listar/alterar usuários, então recebo `403` (RN-006) — teste E2E obrigatório.
- [ ] Dado o `RbacPolicy::can(role, action)`, quando avaliado em unidade, então reflete a matriz admin/member.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/users` | admin | listar usuários | `GET /api/users` | Não |
| `/users/{id}/role` | admin | alterar role | `PUT /api/users/{id}/role` | Sim |

**Navegação**: `/users*` exige `role == admin`, senão 403/redirect; item de menu só para admin.
**Entidades / use cases UI**: `UserSummary` → `ListUsersUseCase`/`AssignRoleUseCase` via `IUserApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: sem gestão de usuários no mobile.

---

### US-013: Perfil do usuário e troca de senha

**Épico**: EP-001
**Como** usuário, **quero** ver/editar meu perfil e trocar minha senha, **para que** eu mantenha meus dados corretos e seguros.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-011, RN-007
**Bloqueada por**: US-010

**Critérios de Aceite**:
- [ ] Dado um usuário autenticado, quando carrego `/api/me`, então vejo meu perfil.
- [ ] Dado que troco a senha com a senha atual correta, quando envio, então a nova senha é persistida em hash (RN-007).
- [ ] Dado senha atual incorreta, quando troco, então recebo a lista completa de erros.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/profile` | usuário | ver/editar perfil | `GET/PUT /api/me` | Sim |
| `/profile/password` | usuário | trocar senha | `PUT /api/me/password` | Sim |

**Navegação**: item "Perfil" sempre visível para sessão ativa.
**Entidades / use cases UI**: `ProfileForm`/`ChangePasswordForm` → `LoadProfileUseCase`/`UpdateProfileUseCase`/`ChangePasswordUseCase` via `IProfileApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `ProfileScreen`.

---

### US-014: Web admin de autenticação (login, guards, usuários, perfil)

**Épico**: EP-001
**Como** operador/admin, **quero** as telas de autenticação no Leptos, **para que** a sessão, os guards e o RBAC funcionem no painel.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-010, RF-011, RNF-004
**Bloqueada por**: US-011

**Critérios de Aceite**:
- [ ] Dado usuário sem sessão, quando acessa rota privada, então é redirecionado a `/login`.
- [ ] Dado login bem-sucedido, quando a sessão inicia, então o menu mostra "Usuários" apenas para admin.
- [ ] Dado um formulário com erros do backend, quando submeto, então a **lista completa** de erros é exibida (RN-008).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/login` | operador | autenticar | `POST /api/auth/login` | Sim |
| `/logout` | operador | encerrar | `POST /api/auth/logout` | Não |
| `/users`, `/users/new`, `/users/{id}/role` | admin | gerir usuários | `GET/POST/PUT` | Sim |
| `/profile`, `/profile/password` | usuário | perfil/senha | `GET/PUT` | Sim |

**Navegação**: guards de rota + RBAC no shell; redirect `/login` sem token.
**Entidades / use cases UI**: `AuthSession`, `LoginForm`, `UserSummary`, `UserForm`, `ProfileForm`, `ChangePasswordForm` → use cases de auth/user/profile via repositórios HTTP.

**Telas e fluxos (mobile)** — *release futura (R1)*: `LoginScreen` + `ProfileScreen`.

---

## EP-002 — Catalog (BC-01, Core)

### US-020: Value Objects do Catalog (RN-003/RN-005/RN-009)

**Épico**: EP-002
**Como** desenvolvedor, **quero** o conjunto de VOs do Catalog, **para que** todas as entradas sejam validadas antes de persistir.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RN-003, RN-005, RN-009
**Bloqueada por**: US-001, US-004

**Critérios de Aceite**:
- [ ] Dado `Period` com `start > end`, quando crio, então retorna erro `RN-003`.
- [ ] Dado `TechTag` com espaços/maiúsculas, quando crio, então é normalizada (trim+lowercase+colapsa) e rejeita vazio/>40 — RN-005.
- [ ] Dado qualquer VO inválido, quando crio, então `DomainErrors` acumula **todas** as violações (RN-009/RN-008).

**Telas e fluxos (web)**: N/A (fundação de domínio; consumida por US-027).
**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-021: Aggregate Project (create/rename/status/archive) + owner válido

**Épico**: EP-002
**Como** equipe, **quero** cadastrar, editar e arquivar projetos com dono válido, **para que** o portfólio reflita o ciclo de vida correto.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-003, RN-001, RN-002, RN-003
**Bloqueada por**: US-020, US-010

**Critérios de Aceite**:
- [ ] Dado projeto com `status ∈ {Completed, Cancelled}`, quando arquivo, então `status := Archived` e `archived_at := now` (RN-001).
- [ ] Dado projeto `Planned/InProgress`, quando tento arquivar, então recebo erro `RN-001` na lista.
- [ ] Dado `owner_id` inexistente, quando crio/atribuo, então falha com lista completa via `UserDirectoryPort` (RN-002/DEC-013).
- [ ] Dado `change_status`, quando a transição é para trás, então é rejeitada (DEC-011: Planned→InProgress→Completed/Cancelled→Archived).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/projects/new` | equipe | criar projeto | `POST /api/projects` | Sim |
| `/projects/{id}/edit` | equipe | editar/arquivar | `PUT /api/projects/{id}`, `POST /api/projects/{id}/archive` | Sim |

**Navegação**: botão "Arquivar" habilitado só se `Completed/Cancelled`.
**Entidades / use cases UI**: `ProjectForm` → `SaveProjectUseCase`/`ArchiveProjectUseCase` via `IProjectApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `ProjectFormScreen`.

---

### US-022: Aggregate Team + Member (único por e-mail na equipe)

**Épico**: EP-002
**Como** equipe, **quero** cadastrar equipes e membros com papel, **para que** cada pessoa seja única na equipe.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-004, RN-004
**Bloqueada por**: US-020

**Critérios de Aceite**:
- [ ] Dado uma equipe, quando adiciono dois membros com o mesmo e-mail normalizado, então o segundo é rejeitado — RN-004/DEC-012.
- [ ] Dado a mesma pessoa em duas equipes diferentes, quando adiciono, então é permitido (Member interno ao Team) — DEC-012.
- [ ] Dado `remove_member`/`change_member_role`, quando executado, então passa pela raiz do aggregate.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/teams/new` | equipe | criar equipe + membros | `POST /api/teams` | Sim |
| `/teams/{id}/edit` | equipe | editar equipe/membros | `PUT /api/teams/{id}` | Sim |

**Navegação**: menu "Equipes".
**Entidades / use cases UI**: `TeamForm`/`TeamSummary` → `SaveTeamUseCase`/`ListTeamsUseCase` via `ITeamApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-023: Aggregate Technology (catálogo global normalizado)

**Épico**: EP-002
**Como** equipe, **quero** um catálogo global de tecnologias normalizadas, **para que** as tags sejam reutilizáveis e sem duplicatas.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-005, RN-005
**Bloqueada por**: US-020

**Critérios de Aceite**:
- [ ] Dado uma `TechTag` já existente, quando crio de novo, então é rejeitada por unicidade global (índice) — RN-005/DEC-016.
- [ ] Dado uma tech nova, quando crio, então é persistida normalizada e listável.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/technologies` | equipe | listar/criar tech tags | `GET/POST /api/technologies` | Sim |

**Navegação**: menu "Tecnologias".
**Entidades / use cases UI**: `TechTagItem`/`TechForm` → `ListTechnologiesUseCase`/`SaveTechnologyUseCase` via `ITechnologyApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-024: Vínculos N:N Projeto ↔ Equipe / Tecnologia

**Épico**: EP-002
**Como** equipe, **quero** vincular/desvincular equipes e tecnologias a um projeto, **para que** os vínculos sejam consultáveis e idempotentes.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-006
**Bloqueada por**: US-021, US-022, US-023

**Critérios de Aceite**:
- [ ] Dado um projeto e uma equipe, quando vinculo duas vezes, então o vínculo é idempotente (sem duplicata).
- [ ] Dado um vínculo existente, quando desvinculo, então é removido.
- [ ] Dado um projeto carregado, quando leio `team_ids`/`tech_ids`, então refletem os vínculos persistidos.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/projects/{id}/edit` | equipe | vincular equipes/techs | `POST/DELETE /api/projects/{id}/teams\|techs` | Sim |

**Navegação**: dentro do formulário de projeto (multiselect de equipes/tecnologias).
**Entidades / use cases UI**: `ProjectForm` (teamIds/techIds) → `SaveProjectUseCase` via `IProjectApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-025: Listagem/filtro/paginação de projetos

**Épico**: EP-002
**Como** equipe, **quero** listar, filtrar (status/equipe/tech) e paginar projetos, **para que** eu encontre rapidamente o que preciso.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-007, RNF-001
**Bloqueada por**: US-021

**Critérios de Aceite**:
- [ ] Dado filtros `status/team/tech`, quando listo, então o resultado respeita os filtros e é paginado com ordenação estável.
- [ ] Dado 10k registros, quando listo com paginação, então p95 < 200 ms (RNF-001).
- [ ] Dado página fora do range, quando listo, então retorna vazio/página válida (sem erro).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/projects` | equipe | listar/filtrar/paginar | `GET /api/projects?status=&team=&tech=&page=` | Não |

**Navegação**: menu "Projetos"; destaque para detalhe ao clicar.
**Entidades / use cases UI**: `ProjectSummary` → `ListProjectsUseCase` via `IProjectApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `ProjectsListScreen`.

---

### US-026: Dashboard de saúde do portfólio

**Épico**: EP-002
**Como** equipe, **quero** um dashboard com totais por status/equipe/tecnologia, **para que** eu enxergue a saúde do portfólio.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-008, RNF-001
**Bloqueada por**: US-021, US-022, US-023

**Critérios de Aceite**:
- [ ] Dado projetos cadastrados, quando abro o dashboard, então vejo totais por status, por equipe e por tecnologia.
- [ ] Dado 10k registros, quando carrego o dashboard, então p95 < 200 ms (query SQL agregada, sem carregar todos os aggregates).
- [ ] Dado nenhum projeto, quando abro, então mostro totais zerados (sem erro).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/` | equipe | ver dashboard de saúde | `GET /api/health-dashboard` | Não |

**Navegação**: rota inicial do shell autenticado.
**Entidades / use cases UI**: `HealthDashboard` → `GetHealthDashboardUseCase` via `IHealthApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `HomeScreen` (resumo de saúde).

---

### US-027: Web admin do Catalog (telas de projeto/equipe/tecnologia/dashboard)

**Épico**: EP-002
**Como** equipe, **quero** as telas do Catalog no Leptos, **para que** eu gerencie o portfólio pela web.

**Prioridade**: Must
**Estimativa**: 13
**Ref**: RF-003, RF-004, RF-005, RF-006, RF-007, RF-008
**Bloqueada por**: US-021, US-022, US-023, US-025, US-026, US-014

**Critérios de Aceite**:
- [ ] Dado o dashboard em `/`, quando abro, então vejo as seções de saúde.
- [ ] Dado `/projects`, quando filtro/pagino, então a tabela reflete a query.
- [ ] Dado um formulário com erros de domínio, quando submeto, então a lista completa de erros aparece (RN-008).
- [ ] Dado status não arquivável, quando abro `/projects/{id}/edit`, então o botão "Arquivar" fica desabilitado.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/` | equipe | dashboard | `GET /api/health-dashboard` | Não |
| `/projects` | equipe | listar/filtrar/paginar | `GET /api/projects` | Não |
| `/projects/new` | equipe | criar | `POST /api/projects` | Sim |
| `/projects/{id}` | equipe | detalhe | `GET /api/projects/{id}` | Não |
| `/projects/{id}/edit` | equipe | editar/arquivar/vincular | `PUT`, `POST .../archive`, `POST/DELETE .../teams\|techs` | Sim |
| `/teams`, `/teams/new`, `/teams/{id}/edit` | equipe | gerir equipes/membros | `GET/POST/PUT /api/teams` | Sim |
| `/technologies` | equipe | gerir tech tags | `GET/POST /api/technologies` | Sim |

**Navegação**: menu Dashboard/Projetos/Equipes/Tecnologias; tudo sob guard de sessão.
**Entidades / use cases UI**: `ProjectSummary`, `ProjectForm`, `TeamSummary`, `TeamForm`, `TechTagItem`, `TechForm`, `HealthDashboard` → use cases de projeto/equipe/tech/health via `IProjectApi`/`ITeamApi`/`ITechnologyApi`/`IHealthApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: Home, ProjectsList/Detail/Form.

---

## EP-003 — Showcase (BC-02, Supporting)

### US-030: Seed das 20 ideias

**Épico**: EP-003
**Como** dono, **quero** o dataset das 20 ideias carregado de forma idempotente, **para que** a vitrine já exista desde o MVP.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-009
**Bloqueada por**: US-004, US-001

**Critérios de Aceite**:
- [ ] Dado `seed/ideas.json` com 20 entradas (nº 1..20 único), quando aplico o seed, então cada ideia vira uma `ShowcaseEntry`.
- [ ] Dado reexecução do seed, quando aplico, então é idempotente (upsert por `idea_number`, sem duplicar).
- [ ] Dado `release` inválida no seed, quando valido, então o seed falha com erro claro.

**Telas e fluxos (web)**: N/A (seed; exibido por US-032/US-033).
**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-031: Aggregate ShowcaseEntry + update/publish (`Done` exige README + demo link)

**Épico**: EP-003
**Como** equipe/admin, **quero** editar status/link/README de uma entrada, **para que** a vitrine reflita o estado real de cada ideia.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-009, PEND-004 (DEC-014)
**Bloqueada por**: US-030, US-021

**Critérios de Aceite**:
- [ ] Dado `status == Done`, quando publico **sem** README ou **sem** demo link, então é rejeitado — DEC-014.
- [ ] Dado `status == Done` com README + link, quando publico, então `ShowcaseEntryPublished` é registrado (interno).
- [ ] Dado `project_ref` preenchido, quando salvo, então o projeto é validado via `ProjectLookupPort` (existe no Catalog).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/showcase/{idea}/edit` | equipe/admin | editar status/link/README | `PUT /api/showcase/{idea}` | Sim |

**Navegação**: edição exige sessão (`member`/`admin`); leitura é pública.
**Entidades / use cases UI**: `ShowcaseForm` → `UpdateShowcaseEntryUseCase` via `IShowcaseApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*.

---

### US-032: Leitura pública do Showcase (lista/detalhe por release/status)

**Épico**: EP-003
**Como** recrutador/CTO/cliente, **quero** navegar a galeria das 20 ideias e ler o README "Por que esta arquitetura?", **para que** eu conheça a maturidade do portfólio.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-009
**Bloqueada por**: US-030

**Critérios de Aceite**:
- [ ] Dado nenhum token, quando acesso `/api/showcase`, então a leitura pública é permitida.
- [ ] Dado filtro por release/status, quando listo, então o resultado respeita os filtros.
- [ ] Dado `/api/showcase/{idea}`, quando consulto, então retorno card + summary + README + projectRef.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/showcase` | público | galeria por release/status | `GET /api/showcase` | Não |
| `/showcase/{idea}` | público | detalhe + README + link | `GET /api/showcase/{idea}` | Não |

**Navegação**: item "Showcase" público (sem login para leitura).
**Entidades / use cases UI**: `ShowcaseCard`/`ShowcaseDetail` → `ListShowcaseUseCase`/`GetShowcaseEntryUseCase` via `IShowcaseApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `ShowcaseGalleryScreen`/`ShowcaseDetailScreen`.

---

### US-033: Web Showcase (galeria/detalhe público + edição)

**Épico**: EP-003
**Como** público/equipe, **quero** as telas do Showcase no Leptos, **para que** eu navegue a vitrine e (se autorizado) a edite.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-009
**Bloqueada por**: US-031, US-032, US-014

**Critérios de Aceite**:
- [ ] Dado visitante não autenticado, quando abre `/showcase`, então vê a galeria (leitura liberada).
- [ ] Dado visitante não autenticado, quando tenta `/showcase/{idea}/edit`, então é redirecionado a `/login`.
- [ ] Dado admin autenticado, quando publica uma entrada `Done` incompleta, então vê a lista de erros (README/link obrigatórios).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/showcase` | público | galeria | `GET /api/showcase` | Não |
| `/showcase/{idea}` | público | detalhe | `GET /api/showcase/{idea}` | Não |
| `/showcase/{idea}/edit` | equipe/admin | editar | `PUT /api/showcase/{idea}` | Sim |

**Navegação**: galeria pública; edição protegida por sessão.
**Entidades / use cases UI**: `ShowcaseCard`, `ShowcaseDetail`, `ShowcaseForm` → use cases via `IShowcaseApi`.

**Telas e fluxos (mobile)** — *release futura (R1)*: `ShowcaseGalleryScreen`/`ShowcaseDetailScreen`.

---

## EP-004 — Enablers (OpenAPI + Observability) [TECH]

### US-040: OpenAPI consolidado em `/docs`

**Épico**: EP-004
**Como** recrutador/CTO, **quero** um OpenAPI publicado em `/docs`, **para que** eu inspecione endpoints e schemas da API.

**Prioridade**: Must
**Estimativa**: 3
**Ref**: RF-012
**Bloqueada por**: US-027, US-033, US-014 (DTOs/handlers dos BCs prontos)

**Critérios de Aceite**:
- [ ] Dado o agregador `utoipa`, quando acesso `/docs`, então a Swagger UI lista endpoints e schemas de Identity/Catalog/Showcase.
- [ ] Dado os claims do JWT, quando inspeciono a doc, então `sub/role/exp` estão documentados (DEC-010).
- [ ] Dado uma rota nova, quando adiciono `#[utoipa::path]`, então ela aparece automaticamente em `/docs`.

**Telas e fluxos (web)**: N/A (Swagger UI servida pela API).
**Telas e fluxos (mobile)**: N/A.

---

### US-041: Observability (`/health`, `/metrics`, traces OTel)

**Épico**: EP-004
**Como** dono/equipe, **quero** health, métricas Prometheus e traces, **para que** o sistema seja observável.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-013, RNF-008, PEND-005
**Bloqueada por**: US-000, US-004

**Critérios de Aceite**:
- [ ] Dado o serviço no ar, quando acesso `/metrics`, então vejo métricas Prometheus por rota.
- [ ] Dado uma requisição, quando inspeciono traces, então 100% das rotas HTTP geram span (RNF-008).
- [ ] Dado `/health`, quando consulto, então p95 < 20 ms (RNF-002).

**Telas e fluxos (web)**: N/A.
**Telas e fluxos (mobile)**: N/A.

---

## Referência rápida de dependências (grafo)

```
US-000
 ├─ US-001 ─┬─ US-003
 │          └─ US-010 ─┬─ US-011 ─┬─ US-012
 │                     │          ├─ US-014
 │                     │          └─ US-013 (← US-010)
 │                     └─ (US-020)
 ├─ US-002 ─ US-004
 └─ US-004 ─┬─ US-010
            ├─ US-020 ─┬─ US-021 ─┬─ US-024 (← US-022, US-023)
            │          │          ├─ US-025
            │          │          └─ US-026 (← US-022, US-023)
            │          ├─ US-022
            │          └─ US-023
            └─ US-030 ─┬─ US-031 (← US-021) ─ US-033 (← US-032, US-014)
                       └─ US-032 ─────────────────┘

US-027 ← (US-021, US-022, US-023, US-025, US-026, US-014)
US-040 ← (US-027, US-033, US-014)
US-041 ← (US-000, US-004)
```
