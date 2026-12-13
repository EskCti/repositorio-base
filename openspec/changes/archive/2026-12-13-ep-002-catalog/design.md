## Context

Ver `proposal.md` — Why. O EP-001 entregou `modules/identity` com o padrão de camadas `domain → application → infrastructure → interfaces`, `AppState { db: PgPool, auth }` como container de deps transversais (sem injetar `Arc<dyn Repo>`), portas com `async_trait`, erros acumulados via `shared_kernel::DomainResult`/`DomainErrors` e `Page<T>` em `identity/domain/ports.rs`. Migrations embutidas via `sqlx::migrate!("../../migrations")` (PEND-006), sem macros `query!`. O Catalog deve seguir o mesmo padrão para manter coesão do monólito modular.

## Goals / Non-Goals

**Goals:**
- Entregar o BC-01 Catalog no mesmo estilo do Identity, com VOs de validação acumulativa e aggregates consistentes.
- Integração Catalog↔Identity apenas por porta (`UserDirectoryPort`), sem vazar entidade `User`.
- Contrato REST + utoipa por BC e formato de erro `{ "errors": [...] }` estável.

**Non-Goals:**
- Aggregator `/docs` e observability (EP-004).
- Web/mobile: mobile fica para R1; web admin é US-027 (faseada após backend).
- Broker/eventos externos: eventos de domínio são apenas structs no domínio, sem bus/publicação, seguindo o padrão do Identity no MVP.
- Reuso cross-BC de `Page<T>` via refactor do Identity nesta change (evita churn; catalog define `Page<T>` próprio por ora).
- `ProjectLookupPort`/`ProjectRef` consumidos pelo Showcase (EP-003): apenas previstos; implementação fica no EP-003.

## Decisions

- **Layout do módulo** `modules/catalog` espelha `modules/identity`:
  `domain/{value_objects, project, team, technology, ports, events}`,
  `application/{dto, usecases, queries, test_support}`,
  `infrastructure/{sqlx_project_repository, sqlx_team_repository, sqlx_technology_repository}`,
  `interfaces/http/{routes, handlers, error}`.
  *Alternativa:* um único `mod.rs` gigante — rejeitada por quebrar o padrão e a testabilidade.

- **VOs como newtypes validantes** com `DomainResult` acumulando erros. `Period` valida `start<=end` (RN-003); `TechTag` normaliza (trim→lowercase→colapsa espaços, 1..40); `MemberEmail` normaliza minúsculas. Enums de domínio (`ProjectStatus`, `MemberRole`, `TechCategory`) serializam/desserializam delegando a `as_str`/`parse` (round-trip e inputs tolerantes). *Alternativa:* validação só na entidade — rejeitada porque VOs garantem invariantes na borda.

- **Aggregates e vínculos por ID**: `Project` guarda `team_ids: BTreeSet<TeamId>` e `tech_ids: BTreeSet<TechId>` (BTreeSet dá `Ord`/dedupe determinístico); `link_*`/`unlink_*` idempotentes. `Team` contém `Vec<Member>` interno com dedupe por `MemberEmail` (DEC-012). `Technology` carrega `TechTag` + `TechCategory` (enum `Language|Framework|Database|Cloud|Tool|Other`, opcional no aggregate, conforme modelo tático).

- **Transições de status** modeladas no domínio (`DEC-011`): método `change_status(to)` rejeita regressões e `Archived` terminal; `archive()` exige `Completed|Cancelled` (RN-001).

- **Integração Identity (publicada pelo Identity)**: a porta `UserDirectoryPort { async fn user_exists(id) -> bool; async fn get_summary(id) -> Option<UserSummary> }` é definida em `identity/domain/ports.rs` e implementada por `SqlxUserDirectoryAdapter` em `identity/infrastructure` (consulta a tabela `users`), conforme DEC-013/backlog US-021. O `CreateProjectUseCase` (camada application do catalog) depende de `dyn UserDirectoryPort`; o domínio do catalog permanece puro. Direção de dependência: catalog → identity (core usa o OHS genérico), nunca o inverso. *Alternativa:* porta+adapter no catalog — rejeitada para alinhar ao backlog/DEC-013.

- **Autorização**: todos os handlers de Catalog recebem o extractor `AuthUser` (Bearer) já existente no Identity. `admin` e `member` podem escrever (RF-011); sem escopo por dono individual no MVP. O `AppState` já carrega `AuthConfig`, sem novas dependências.

- **Persistência**: FKs lógicas por id (sem FK física cross-módulo) e join tables `project_teams`/`project_techs` com `PRIMARY KEY(project_id, team_id/tech_id)` para idempotência no banco; `members` com `UNIQUE(team_id, email)`; `technologies.tag UNIQUE`. Repositórios usam `sqlx::query` em runtime e transação para gravar aggregate + vínculos.

- **Leitura (CQRS)**: `ListProjectsQuery`/`GetHealthDashboardQuery` como structs de aplicação que chamam `ProjectReadRepository`/`HealthReadRepository`; SQL com `LIMIT/OFFSET`, `ORDER BY` estável e `GROUP BY` para o dashboard (RNF-001, RF-007/008).

- **Eventos**: `ProjectArchived`/`ProjectStatusChanged` modelados como structs em `catalog/domain/events.rs` (sem bus/quem publica), espelhando `identity/domain/events.rs`. O use case de arquivamento constrói o evento; publicação fica para quando houver broker (R2).

- **Migrations**: `0003_catalog_projects.sql` (projects, project_teams, project_techs), `0004_catalog_teams.sql` (teams, members), `0005_catalog_technologies.sql` (technologies). *Alternativa:* uma única migration gigante — rejeitada para granularidade por aggregate.

- **Semântica do Update (PUT parcial-safe)**: `name` é obrigatório; `description`, período, `owner` e `status` são **preservados quando omitidos** (descrição vazia explícita limpa o campo). Evita apagar dados por payload parcial. `status → Archived` só via `archive()`.
- **Erros HTTP**: reutilizar o padrão `ApiError` do Identity mapeando `DomainErrors` → `{ "errors": [...] }`; "project not found" → 404, validação → 400; rejeições de `Json`/`Path` também viram 400 com o mesmo formato.

- **Faseamento inside-out**: US-020 (VOs + testes) → US-021..US-023 (aggregates/use cases/adapters por aggregate) → US-024 (vínculos) → US-025/026 (queries) → US-027 (web) → fechamento.

## Risks / Trade-offs

- **Acoplamento catalog→identity via `UserDirectoryPort`** → Mitigação: porta publicada pelo Identity (OHS), dependência só na camada application do catalog; adapter isolado em `identity/infrastructure`; nenhum tipo de entidade `User` vaza para o domínio do catalog.
- **Duplicidade sob concorrência** (tag/member/vínculo) → Mitigação: constraints no banco (`UNIQUE`) + mapeamento de violação para erro de domínio.
- **Paginação instável** → Mitigação: `ORDER BY` com chave determinística (ex.: `name, id`).
- **Custo de fatiar o épico** → Mitigação: cada US é entregável e testável; gate de cobertura ≥95% só no fechamento.
- **`Set` de VOs não ser `Hash`** → Mitigação: usar `BTreeSet` (ordenação determinística, sem necessidade de `Hash`).
