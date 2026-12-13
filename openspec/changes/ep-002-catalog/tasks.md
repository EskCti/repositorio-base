## 1. US-020 — VOs do Catalog (primeira fatia)

- [x] 1.1 Criar `modules/catalog` (mod.rs + camadas) e registrar em `modules/mod.rs`; verificar `cargo build -p api`
- [x] 1.2 Implementar `ProjectId`, `ProjectName` (2..=120), `ProjectDescription` (≤2000), `OwnerId`, `ProjectStatus` (enum) e `Period` (RN-003); verificar `cargo test -p api` dos VOs
- [x] 1.3 Implementar `TeamId`/`TeamName`, `MemberId`/`MemberName`/`MemberEmail`/`MemberRole`, `TechId`/`TechTag` (RN-005) e `TechCategory`; verificar testes de normalização
- [x] 1.4 Cobrir acumulação de erros (RN-008/RN-009) nos testes de VO; verificar `cargo test -p api catalog`

## 2. US-021 — Aggregate Project + owner válido

- [ ] 2.1 Implementar `Project` (create/rename/change_description/change_status/archive/assign_owner/link_*/unlink_*/is_archived) com RN-001 e DEC-011; verificar testes de transição e arquivamento
- [ ] 2.2 Definir porta `ProjectRepository` (`save/find_by_id/delete/exists`); verificar compilação
- [ ] 2.3 Criar DTOs `ProjectInDTO`/`ProjectOutDTO` (serde + ToSchema); verificar `cargo build -p api`
- [ ] 2.4 Implementar `CreateProjectUseCase` validando owner via `UserDirectoryPort` (RN-002/DEC-013; fake nos testes); verificar teste de owner inválido/válido
- [ ] 2.5 Implementar `UpdateProjectUseCase` + `ArchiveProjectUseCase` (evento `ProjectArchived` como struct, sem bus); verificar testes
- [ ] 2.6 Implementar `ProjectSqlxRepository` (inclui Sets via join tables); verificar teste de integração quando `DATABASE_URL` disponível
- [ ] 2.7 Definir `UserDirectoryPort` em `identity/domain/ports.rs` e implementar `SqlxUserDirectoryAdapter` em `identity/infrastructure` (consulta `users` sem expor entidade); verificar teste do adapter
- [ ] 2.8 Criar migrations `projects`/`project_teams`/`project_techs`; verificar boot aplicando migrations (`cargo run -p api`)
- [ ] 2.9 Expor `/api/projects` (POST/PUT/archive) protegido por `AuthUser` (admin+member), com `{errors:[...]}`; verificar teste de router (401 sem token)
- [ ] 2.10 Anotar DTOs/handlers de Project com utoipa; verificar `cargo build -p api`
- [ ] 2.11 Escrever unit + e2e de Project (arquivar RN-001, transições, owner, Period); verificar `cargo test -p api` e e2e

## 3. US-022 — Team + Member

- [ ] 3.1 Implementar `Team`+`Member` com dedupe por `MemberEmail` (RN-004/DEC-012); verificar testes
- [ ] 3.2 Definir porta `TeamRepository`; verificar compilação
- [ ] 3.3 Criar DTOs de Team/Member; verificar build
- [ ] 3.4 Implementar use cases de equipe/membros; verificar testes
- [ ] 3.5 Implementar `TeamSqlxRepository`; verificar integração
- [ ] 3.6 Criar migration `teams`/`members` (UNIQUE(team_id,email)); verificar boot
- [ ] 3.7 Expor `/api/teams` (GET/POST/PUT) protegido por `AuthUser` + utoipa; verificar testes de router (401 sem token)
- [ ] 3.8 Unit + e2e de equipes/membros; verificar `cargo test -p api`

## 4. US-023 — Technology (catálogo global)

- [ ] 4.1 Implementar `Technology` (create/rename/change_category, tag normalizada); verificar testes
- [ ] 4.2 Definir porta `TechnologyRepository` (`find_by_tag`); verificar compilação
- [ ] 4.3 Criar DTOs de Technology; verificar build
- [ ] 4.4 Implementar `CreateTechnologyUseCase` com rejeição de duplicata global (DEC-016); verificar testes
- [ ] 4.5 Implementar `TechnologySqlxRepository` (violação de unicidade → erro de domínio); verificar integração
- [ ] 4.6 Criar migration `technologies` (tag UNIQUE); verificar boot
- [ ] 4.7 Expor `/api/technologies` (GET/POST) protegido por `AuthUser` + utoipa; verificar testes de router (401 sem token)
- [ ] 4.8 Unit + e2e de technologies; verificar `cargo test -p api`

## 5. US-024 — Vínculos N:N idempotentes

- [ ] 5.1 Implementar use cases Link/Unlink Project↔Team/Tech idempotentes; verificar teste de idempotência
- [ ] 5.2 Expor `POST/DELETE /api/projects/{id}/teams` e `/techs` protegido por `AuthUser` (204 no delete); verificar testes de router
- [ ] 5.3 E2E de vínculos (vincular duas vezes não duplica; desvincular remove); verificar e2e

## 6. US-025 — Listagem/filtro/paginação

- [ ] 6.1 Implementar `ListProjectsQuery` + `ProjectFilter` + `Page<T>` (RF-007); verificar testes de filtro
- [ ] 6.2 Implementar leitura SQL paginada (LIMIT/OFFSET, ORDER BY estável); verificar p95 < 200ms (RNF-001)
- [ ] 6.3 Expor `GET /api/projects?status=&team=&tech=&page=` protegido por `AuthUser`; verificar testes de router
- [ ] 6.4 Unit + e2e de filtro/paginação; verificar `cargo test -p api`

## 7. US-026 — Dashboard de saúde

- [ ] 7.1 Implementar `GetHealthDashboardQuery` (totals by status/team/technology, RF-008); verificar testes (zero e com dados)
- [ ] 7.2 Implementar agregações SQL (`GROUP BY`); verificar integração
- [ ] 7.3 Expor `GET /api/health-dashboard` protegido por `AuthUser`; verificar testes de router
- [ ] 7.4 E2E de dashboard; verificar e2e

## 8. US-027 — Web admin do Catalog

- [ ] 8.1 Criar entidades UI do Catalog (DTO espelho) em `web-leptos`; verificar `cargo leptos build`
- [ ] 8.2 Criar use cases UI + repositories HTTP (preservando `{errors:[...]}`); verificar testes de use case UI
- [ ] 8.3 Criar páginas `/`, `/projects`, `/projects/new`, `/projects/{id}`, `/projects/{id}/edit`, `/teams`, `/technologies`; verificar `cargo leptos build`
- [ ] 8.4 Criar formulários (multiselect equipes/techs; lista completa de erros); verificar `cargo leptos build`
- [ ] 8.5 Testes dos use cases UI com repositórios mockados; verificar `cargo test -p web-leptos`

## 9. Fechamento EP-002

- [ ] 9.1 Garantir cobertura ≥95% em domain+application do catalog; verificar `cargo llvm-cov -p api --summary-only --fail-under-lines 95`
- [ ] 9.2 CI verde (fmt/clippy/test/coverage/e2e); verificar `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
- [ ] 9.3 Rodar `bash scripts/check-memory-rs.sh` sem findings críticos; verificar saída
- [ ] 9.4 Atualizar `AGENTS.md` (raiz e `crates/api`) com estado do EP-002; verificar diff revisado
