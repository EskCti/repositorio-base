## Why

O EP-001 entregou Identity, mas o produto ainda não tem o núcleo de maior valor de domínio: o catálogo de projetos, equipes e tecnologias. Sem o EP-002 (BC-01 Catalog) não há como cadastrar o portfólio, refletir o ciclo de vida dos projetos, organizar pessoas ou medir a saúde do portfólio — nem alimentar o Showcase (EP-003), que depende de `ProjectRef`.

## What Changes

- Introduzir o módulo `crates/api/src/modules/catalog` (BC-01, Core) com camadas `domain → application → infrastructure → interfaces`.
- Criar Value Objects de validação acumulativa (RN-008) para Project, Team/Member e Technology.
- Criar os aggregates `Project`, `Team` (com `Member` interno) e `Technology`, com invariantes:
  - `Project::archive()` só em `Completed|Cancelled` (RN-001) e transições de status só para frente (DEC-011).
  - `owner_id` validado sincronamente via `UserDirectoryPort` (porta + adapter no módulo Identity — RN-002/DEC-013).
  - `Member` único por `MemberEmail` normalizado dentro da equipe; mesma pessoa em N equipes (RN-004/DEC-012).
  - `TechTag` normalizado (trim+lowercase+colapsa espaços) com unicidade global do catálogo (RN-005/DEC-016).
- Adicionar use cases de escrita (create/update/archive, teams/members, technologies) e vínculos N:N idempotentes Project↔Team/Technology.
- Modelar eventos `ProjectArchived`/`ProjectStatusChanged` como structs no domínio (sem bus/publicação), seguindo o padrão do Identity.
- Adicionar queries CQRS de leitura: `ListProjectsQuery` (filtro status/team/tech + paginação estável) e `GetHealthDashboardQuery` (agregações por status/equipe/tecnologia).
- Adicionar persistência sqlx com migrations `projects`, `project_teams`, `project_techs`, `teams`, `members`, `technologies` (FKs lógicas por id; unique pairs).
- Expor endpoints REST em `/api/projects`, `/api/teams`, `/api/technologies`, `/api/health-dashboard` (Bearer JWT obrigatório; admin e member escrevem) com erros `{ "errors": [...] }`.
- Anotar DTOs/handlers com utoipa (camada por BC; aggregator `/docs` fica no EP-004).
- Entregar o web admin do Catalog em `web-leptos` (entidades, use cases UI, repositories HTTP, páginas e formulários), preservando `{errors:[...]}` (DEC-015/RN-008).

A entrega é faseada (inside-out): começa por **US-020 (VOs + testes)** e evolui por US-021..US-027 e fechamento.

## Capabilities

### New Capabilities
- `catalog`: catálogo de projetos/equipes/tecnologias — invariantes de ciclo de vida, owner válido, unicidade de membro e tag, vínculos N:N idempotentes, listagem/filtro/paginação, dashboard de saúde e exposição REST/OpenAPI.

### Modified Capabilities
<!-- Nenhuma capability existente tem requisitos alterados; Identity permanece como está (só ganha o adapter UserDirectoryPort, sem mudança de requisito). -->

## Impact

- **Novo código**: `crates/api/src/modules/catalog/**` (domain/application/infrastructure/interfaces).
- **Identity**: define `UserDirectoryPort` (`user_exists`/`get_summary` em `identity/domain/ports.rs`) e implementa `SqlxUserDirectoryAdapter` (`identity/infrastructure`) lendo a tabela `users`, sem expor a entidade cross-BC. Sem mudança de contrato externo do Identity.
- **Migrations**: `0003_catalog_projects.sql` e seguintes (projects, project_teams, project_techs, teams, members, technologies).
- **Router raiz** (`crates/api/src/lib.rs`): merge das rotas de catalog.
- **Web**: `crates/web-leptos/src/features/catalog/**` + rotas `/`, `/projects`, `/teams`, `/technologies`.
- **Dependências**: utoipa (já presente) para docs por BC; sqlx/axum já presentes. Sem novas crates de infraestrutura.
- **Fora de escopo**: aggregator `/docs` e observability (EP-004); mobile Dioxus (R1).
