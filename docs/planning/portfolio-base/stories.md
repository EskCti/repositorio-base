# User Stories — Portfolio Hub (MVP + complemento EP-107)

**Baseado em**: `docs/discovery/portfolio-base/requirements.md` (RF-001..RF-014, RN-001..RN-009) + `docs/discovery/ml-pricer/requirements.md` (RF-015..RF-023, RN-010..RN-019) + `docs/modeling/portfolio-base/ddd-tactical-model.md`
**Perfil de entrega**: `docs/planning/portfolio-base/delivery-profile.md`
**Data**: 2026-12-11 (MVP) · 2026-12-30 (complemento EP-107)
**Formato**: T04 (Como/quero/para + Given/When/Then) · Fibonacci (1,2,3,5,8,13) · MoSCoW
**Superfícies**: API + Web admin (Leptos) no MVP e no EP-107; Mobile (Dioxus) = **release futura (R1)** e **fora do EP-107** (DEC-030).
**Total**: **30 stories** = 24 do MVP + 6 do complemento (EP-107, US-050..US-055)

> Convenção de IDs: `US-0xx` = Bootstrap (EP-000) · `US-1xx` = Identity (EP-001) · `US-2xx` = Catalog (EP-002) · `US-3xx` = Showcase (EP-003) · `US-4xx` = Enablers (EP-004) · `US-5xx` = Precificador ML (EP-107, complemento).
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

## EP-107 — Precificador/Auditor Mercado Livre (BC-04 `ml-pricing`, Core — complemento MVP nº 1)

> Baseado em `docs/discovery/ml-pricer/requirements.md` (RF-015..RF-023, RN-010..RN-019, RNF-016..RNF-025) e `docs/planning/plano-complemento-portfolio-hub.md`.
> Critério de pronto do épico: **substituir a planilha de margens atual pela tela do Hub** na operação do dono.
> Superfícies: **API + Web** (Mobile = **Não** — DEC-030). Hipóteses `[suposição]` (PEND-009..PEND-018) validadas no gate T10/T11 (`docs/discovery/ml-pricer/validation.md`).

### US-050: VOs + aggregate `Offer` (gestão de ofertas/anúncios)

**Épico**: EP-107
**Como** dono/operador, **quero** cadastrar, editar, listar, detalhar e excluir ofertas com custo, tarifa, frete, preço, margem alvo e dados fiscais validados, **para que** a base do precificador reflita a operação real sem erro manual.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-015, RF-021, RN-010, RN-014, RN-015, RN-019
**Bloqueada por**: US-001, US-004, US-010

**Critérios de Aceite**:
- [ ] Dado a oferta do cenário A (custo 10000c, tarifa 0, frete 0, preço 12500c, alvo 2000 bps), quando crio, então `201` com oferta persistida e `code` normalizado (`trim`+maiúsculas).
- [ ] Dado oferta com múltiplos campos inválidos (preço ≤ 0, margem > 100%, título vazio), quando crio, então `DomainErrors` acumula **todas** as violações e a API responde `400 {errors:[...]}` (RN-008/RN-014).
- [ ] Dado `code` já existente, quando crio, então conflito `409` sem sobrescrever silenciosamente.
- [ ] Dado dados fiscais vazios, quando salvo, então permanecem ausentes (`None`/`NULL`), sem default (RN-015).
- [ ] Dado `NCM="123"`, `EAN="123"`, `CSOSN="12"` (cenário H), quando salvo, então 3 erros acumulados e nada é persistido.
- [ ] Dado oferta com status `Inactive`, quando listo, então o status reflete a inativação (sem excluir).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/pricing/offers/new` | operador autenticado | criar oferta | `POST /api/pricing/offers` | Sim |
| `/pricing/offers/{id}` | operador autenticado | detalhe/editar/excluir | `GET/PUT/DELETE /api/pricing/offers/{id}` | Sim |

**Navegação**: item "Precificador" no shell; tudo sob `RequireAuth` (RN-018).
**Entidades / use cases UI**: `OfferForm`/`OfferDetail` → `SaveOfferUseCase`/`DeleteOfferUseCase` via `IOfferApi`.

**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### US-051: Cálculo de "você recebe", lucro, margem e preço sugerido

**Épico**: EP-107
**Como** dono/operador, **quero** ver "você recebe", lucro, margem atual e preço sugerido de cada oferta e simular cenários, **para que** eu decida preço e atinja a margem alvo sem a planilha.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-016, RF-017, RN-011, RN-012, RN-013
**Bloqueada por**: US-050

**Critérios de Aceite**:
- [ ] Dado o cenário A (custo 10000c; tarifa 0; frete 0; preço 12500c; alvo 2000 bps), quando calculo, então recebe 12500c; lucro 2500c; margem 2000 bps; sugerido 12500c.
- [ ] Dado o cenário B (custo 10000c; tarifa 1200 bps; frete 2000c; preço 20000c; alvo 2000 bps), quando calculo, então recebe 15600c; lucro 5600c; margem 2800 bps; sugerido 17647c (RN-013/tolerância 1 bp).
- [ ] Dado o cenário C (tarifa fixa 400c; frete 1000c; custo 5000c; preço 7111c; alvo 1000 bps), quando calculo, então recebe 5711c; lucro 711c; margem 1000 bps; sugerido 7111c.
- [ ] Dado o cenário D (tarifa 6000 bps + alvo 4000 bps), quando calculo, então erro de domínio na lista completa (`400 {errors}`), nunca `NaN`/infinito (RN-012).
- [ ] Dado o cenário E (preço 13000c; custo 10000c; tarifa 1000 bps; frete 2000c), quando calculo, então lucro −300c e margem −231 bps.
- [ ] Dado simulação via `POST /api/pricing/simulate`, quando executo, então o resultado é calculado e **nada é persistido**.
- [ ] Dado revisão/teste das fórmulas, quando inspeciono, então não há `f64` em dinheiro/percentual (RN-010).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/pricing/offers/{id}` | operador autenticado | ver cálculo + simular | `GET /api/pricing/offers/{id}`, `POST /api/pricing/simulate` | Parcial (campos da oferta) |
| `/pricing` | operador autenticado | ver margem atual/alvo/sugerido na lista | `GET /api/pricing/offers` | Não |

**Navegação**: bloco de cálculo no detalhe; colunas de margem/sugerido no painel.
**Entidades / use cases UI**: `PricingCalculation` → `SimulatePricingUseCase`/`GetOfferUseCase` via `IOfferApi`.

**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### US-052: Relatório de divergências de anúncio

**Épico**: EP-107
**Como** dono/operador, **quero** um relatório de divergências com severidade e filtros, **para que** eu priorize anúncios com prejuízo, margem abaixo do alvo, custo ausente ou dado fiscal ausente/inválido.

**Prioridade**: Must
**Estimativa**: 5
**Ref**: RF-019, RN-016
**Bloqueada por**: US-051

**Critérios de Aceite**:
- [ ] Dado o cenário E (lucro < 0), quando consulto divergências, então aparece `Loss` com severidade `Critical`.
- [ ] Dado o cenário F (margem 1857 bps < alvo 2000 bps; gap 143 bps), quando consulto, então aparece `MarginBelowTarget` com severidade `Medium`; gap ≥ 500 bps → `High`.
- [ ] Dado o cenário G (custo 0; sem NCM/EAN/CSOSN), quando consulto, então aparecem `MissingCost` (`Medium`) e `MissingTaxData` (`Low`).
- [ ] Dado filtros `severity`/`kind` e paginação, quando aplico, então o relatório reflete os filtros com ordenação estável.
- [ ] Dado oferta sem divergência, quando consulto o relatório, então ela não aparece.

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/pricing/divergences` | operador autenticado | filtrar/listar divergências por severidade/tipo | `GET /api/pricing/divergences` | Não (filtros) |

**Navegação**: link de cada divergência para `/pricing/offers/{id}`; item "Precificador" no shell.
**Entidades / use cases UI**: `DivergenceReport`/`DivergenceItem` → `ListDivergencesUseCase` via `IDivergenceApi`.

**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### US-053: Importação assistida CSV com validação e relatório de rejeitadas

**Épico**: EP-107
**Como** dono/operador, **quero** importar minha planilha CSV de ofertas com validação linha a linha e relatório de erros, **para que** eu migre a operação sem digitar tudo e sem perder dados fiscais.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-020, RF-021, RN-014, RN-015, RN-017
**Bloqueada por**: US-050

**Critérios de Aceite**:
- [ ] Dado o CSV de amostra (`spreadsheet-analysis.md`), quando importo, então SKU-001/002/004 são aceitos (SKU-002/004 com divergência fiscal) e SKU-003 é rejeitado com 3 erros (`NCM`/`EAN`/`CSOSN`) (cenário H).
- [ ] Dado o relatório de importação, quando consulto, então contém `totalRows`, `acceptedRows`, `rejectedRows`, `errors[{line, field, message}]`.
- [ ] Dado linha inválida, quando importo, então ela não persiste parcialmente e todas as violações da linha são acumuladas (RN-014).
- [ ] Dado `code` já existente, quando importo linha válida, então faço `upsert` por `code` `[suposição]` (RN-017/PEND-012).
- [ ] Dado arquivo > `PRICING_IMPORT_MAX_BYTES`, quando importo, então `413`; linhas > `PRICING_IMPORT_MAX_ROWS` → `400` (RNF-020).
- [ ] Dado cabeçalho ausente/inválido ou arquivo vazio, quando importo, então `400 {errors:[...]}`.
- [ ] Dado a importação, quando inspeciono, então não há chamada de escrita ao Mercado Livre (RN-019).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/pricing/import` | operador autenticado | upload/colagem CSV + relatório de erros | `POST /api/pricing/import` | Sim (upload/colagem) |

**Navegação**: link para `/pricing` após importação; relatório de erros na própria tela.
**Entidades / use cases UI**: `ImportReport` → `ImportOffersUseCase` via `IImportApi`.

**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### US-054: API REST autenticada + OpenAPI + métricas do precificador

**Épico**: EP-107
**Como** cliente web/operador, **quero** endpoints autenticados com `{errors:[...]}`, OpenAPI e métricas, **para que** o precificador seja consumido com segurança, contrato claro e observabilidade.

**Prioridade**: Must
**Estimativa**: 8
**Ref**: RF-018, RF-023, RN-018, RN-019, RNF-018, RNF-019, RNF-020, RNF-021
**Bloqueada por**: US-050, US-051, US-052, US-053

**Critérios de Aceite**:
- [ ] Dado sem Bearer ou token inválido, quando chamo qualquer rota `/api/pricing/*`, então `401` (RNF-018/RN-018).
- [ ] Dado `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate`, `POST /api/pricing/import`, `GET /api/pricing/divergences`, quando chamo autenticado, então os contratos respondem `200`/`201`/`204` e `404` para oferta inexistente.
- [ ] Dado erro de validação/conflito/limite, quando ocorre, então `400`/`409`/`413` com `{errors:[...]}` (RN-008).
- [ ] Dado `/docs`, quando consulto, então a tag `ml-pricing` lista todos os endpoints/schemas (RNF-019).
- [ ] Dado `/metrics` e traces, quando exercito o BC, então há contadores `pricing_*` e spans `pricing_calculate`/`pricing_import` (RNF-021).
- [ ] Dado o módulo, quando inspeciono, então não existe rota pública nem adapter de escrita no Mercado Livre (RN-019).

**Telas e fluxos (web)**: N/A (contrato consumido por US-055).
**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### US-055: Web admin do precificador (painel, CRUD, importação, divergências)

**Épico**: EP-107
**Como** dono/operador, **quero** as telas do precificador no shell admin, **para que** eu substitua a planilha de margens no dia a dia.

**Prioridade**: Must
**Estimativa**: 13
**Ref**: RF-022, RF-023, RN-008, RN-018, RNF-024
**Bloqueada por**: US-054, US-014

**Critérios de Aceite**:
- [ ] Dado `/pricing`, quando abro autenticado, então vejo painel de margens com filtros, paginação e estado vazio com CTAs (importar/criar).
- [ ] Dado `/pricing/offers/new` e `/pricing/offers/{id}`, quando salvo/edito/excluo/simulo, então o fluxo reflete a API e exibe cálculo e divergências.
- [ ] Dado erro de domínio/HTTP, quando submeto, então a **lista completa** de `{errors:[...]}` é exibida (RN-008).
- [ ] Dado `/pricing/import`, quando envio CSV, então vejo o relatório com linhas aceitas/rejeitadas e erros por linha/campo.
- [ ] Dado `/pricing/divergences`, quando filtro por severidade/tipo, então a tabela reflete o filtro com link para o detalhe.
- [ ] Dado o shell, quando autenticado, então vejo o item "Precificador" no menu; sem sessão → redirect `/login` (`RequireAuth`).
- [ ] Dado auditoria de acessibilidade, quando avalio as telas críticas, então não há violações WCAG 2.2 AA críticas (labels, foco, contraste, não só cor) (RNF-024).
- [ ] Dado o mobile, quando procuro telas do precificador, então não há (DEC-030).

**Telas e fluxos (web)**:
| Rota / tela | Persona | Ação | API | Form? |
|---|---|---|---|---|
| `/pricing` | operador autenticado | painel/lista de margens com filtros/paginação | `GET /api/pricing/offers` | Não |
| `/pricing/offers/new` | operador autenticado | criar oferta | `POST /api/pricing/offers` | Sim |
| `/pricing/offers/{id}` | operador autenticado | detalhe/edição/cálculo/simular/excluir | `GET/PUT/DELETE /api/pricing/offers/{id}`, `POST /api/pricing/simulate` | Sim |
| `/pricing/import` | operador autenticado | importação assistida + relatório | `POST /api/pricing/import` | Sim |
| `/pricing/divergences` | operador autenticado | relatório de divergências com severidade/filtros | `GET /api/pricing/divergences` | Não |

**Navegação**: item "Precificador" no menu; sub-atalhos Painel/Nova oferta/Importar/Divergências; todas as rotas sob `RequireAuth`.
**Entidades / use cases UI**: `OfferSummary`, `OfferDetail`, `OfferForm`, `PricingCalculation`, `DivergenceReport`, `ImportReport` → `ListOffersUseCase`, `GetOfferUseCase`, `SaveOfferUseCase`, `DeleteOfferUseCase`, `SimulatePricingUseCase`, `ImportOffersUseCase`, `ListDivergencesUseCase` via `IOfferApi`/`IImportApi`/`IDivergenceApi`.

**Telas e fluxos (mobile)** — *fora do MVP (DEC-030)*.

---

### Fechamento EP-107

- [ ] `test:unit`/`test:coverage`: ≥95% em domain+application do `ml_pricing` (`cargo llvm-cov`).
- [ ] `test:e2e`: fluxo crítico login → importar/ criar → painel → detalhe/ cálculo → divergências; `401` sem token; `400/409/413` com `{errors:[...]}`; `import` com cenário H.
- [ ] `quality:ci-verify`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` verdes.
- [ ] `quality:memory-leak`: `bash scripts/check-memory-rs.sh` sem findings críticos.
- [ ] `docs`: `AGENTS.md` (API/web) e `backlog.md` atualizados; nenhuma planilha real/dado de fornecedor versionado (RNF-023).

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

# Complemento EP-107 (ml-pricing)
US-050 ← (US-001, US-004, US-010)
US-051 ← US-050
US-052 ← US-051
US-053 ← US-050
US-054 ← (US-050, US-051, US-052, US-053)
US-055 ← (US-054, US-014)
```
