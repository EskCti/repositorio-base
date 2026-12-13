## 1. US-030 — VOs, aggregate e seed das 20 ideias

- [ ] 1.1 Criar `modules/showcase` (mod.rs + camadas) e registrar em `modules/mod.rs`; verificar `cargo build -p api`
- [ ] 1.2 Implementar VOs (`ShowcaseEntryId`, `IdeaNumber`, `IdeaTitle`, `IdeaSummary`, `ReleaseTag`, `ShowcaseStatus`, `DemoLink`, `ReadmeMarkdown`, `ProjectRef`) com acúmulo de erros; verificar `cargo test -p api`
- [ ] 1.3 Implementar `ShowcaseEntry` (`create/update_content/change_status/link_project/unlink_project/publish`) com DEC-014 e testes
- [ ] 1.4 Definir porta `ShowcaseEntryRepository` (`save/find_by_id/find_by_idea_number/delete/bulk_upsert_seed`); verificar compilação
- [ ] 1.5 Implementar `ShowcaseSqlxRepository` (upsert por `idea_number`) ; verificar integração
- [ ] 1.6 Criar migration `0006_showcase_entries.sql` (idea_number UNIQUE, CHECKs); verificar boot
- [ ] 1.7 Criar `seed/ideas.json` (20 ideias) e `SeedShowcaseUseCase` idempotente; verificar testes
- [ ] 1.8 Criar runner de seed de dev (`SHOWCASE_SEED_ON_BOOT`); verificar boot idempotente

## 2. US-031 — Edição e publicação

- [ ] 2.1 Criar DTOs (`ShowcaseEntryInDTO`, `ShowcaseEntryOutDTO`, `ShowcaseCardDTO`); verificar build
- [ ] 2.2 Implementar `UpdateShowcaseEntryUseCase` (status/link/README, publish DEC-014) + testes
- [ ] 2.3 Publicar `ProjectLookupPort` no Catalog (`project_exists`) + adapter sqlx; verificar testes
- [ ] 2.4 Validar `project_ref` via `ProjectLookupPort` no use case; verificar testes
- [ ] 2.5 Expor `PUT /api/showcase/{idea}` (AuthUser; 200/400/404) com `{errors:[...]}`; verificar testes de router
- [ ] 2.6 Anotar DTOs/handlers com utoipa; verificar build
- [ ] 2.7 Unit + e2e de edição/publish (sem link → 400; com link+README → 200)

## 3. US-032 — Leitura pública

- [ ] 3.1 Implementar `ListShowcaseQuery` (filtro release/status + paginação) e `GetShowcaseEntryQuery`; verificar testes
- [ ] 3.2 Implementar leitura SQL (cards + detalhe, ORDER BY idea_number); verificar integração
- [ ] 3.3 Expor `GET /api/showcase` e `GET /api/showcase/{idea}` **públicos**; verificar testes de router
- [ ] 3.4 Unit + e2e de leitura pública (sem token → 200; filtro por release; detalhe por idea)

## 4. US-033 — Web Showcase

- [ ] 4.1 Criar entidades UI (`ShowcaseCard`, `ShowcaseDetail`, `ShowcaseForm`); verificar `cargo leptos build`
- [ ] 4.2 Criar use cases UI + repositório HTTP (preservando `{errors:[...]}`); verificar testes de use case UI
- [ ] 4.3 Criar páginas `/showcase`, `/showcase/{idea}` e `/showcase/{idea}/edit` (edição protegida); verificar `cargo leptos build`
- [ ] 4.4 Criar formulário de edição (status/link/README) com exibição da lista completa de erros; verificar build
- [ ] 4.5 Testes dos use cases UI com mocks; verificar `cargo test -p web-leptos`

## 5. Fechamento EP-003

- [ ] 5.1 Garantir cobertura ≥95% em domain+application do showcase; verificar `cargo llvm-cov -p api --fail-under-lines 95`
- [ ] 5.2 CI verde (fmt/clippy/test/coverage/e2e); verificar comando do DoD
- [ ] 5.3 Rodar `bash scripts/check-memory-rs.sh`; verificar saída
- [ ] 5.4 Atualizar `AGENTS.md` (raiz, `crates/api`, `crates/web-leptos`) com estado do EP-003
