## Why

O EP-002 entregou o Catalog, mas o produto ainda não tem a **vitrine pública das 20 ideias**: recrutadores, CTOs e clientes não conseguem navegar o portfólio de ideias, ler o README ("por que esta arquitetura?") nem abrir a demo. O EP-003 (BC-02 Showcase) é o subdomínio Supporting que expõe esse catálogo e depende do Catalog para validar `ProjectRef`.

## What Changes

- Introduzir o módulo `crates/api/src/modules/showcase` (BC-02, Supporting) com camadas `domain → application → infrastructure → interfaces`.
- Criar Value Objects: `ShowcaseEntryId`, `IdeaNumber` (1..=20), `IdeaTitle` (2..=120), `IdeaSummary` (≤500), `ReleaseTag` (Mvp/R1..R4), `ShowcaseStatus` (Planned/InProgress/Done), `DemoLink` (http/https, opcional), `ReadmeMarkdown`, `ProjectRef` (`Option<ProjectId>`), com acúmulo de erros (RN-008).
- Criar o aggregate `ShowcaseEntry` (`create/update_content/change_status/link_project/unlink_project/publish`); `publish()` → `Done` MUST exigir README + demo link (DEC-014).
- Criar seed idempotente do dataset das 20 ideias (`seed/ideas.json`) com `idea_number` único 1..20 e `bulk_upsert_seed` por `idea_number`.
- Adicionar use cases de edição (status/link/README) validando `ProjectRef` via `ProjectLookupPort` publicado pelo Catalog.
- Adicionar queries CQRS de leitura: listagem (filtro release/status, paginada) e detalhe por `idea_number`.
- Expor endpoints REST: `GET /api/showcase` e `GET /api/showcase/{idea}` **públicos** (sem auth); `PUT /api/showcase/{idea}` protegido por `AuthUser` (DEC-018), com erros `{ "errors": [...] }`.
- Adicionar migration `0006_showcase_entries` (idea_number unique, colunas do aggregate).
- Anotar DTOs/handlers com utoipa (aggregator `/docs` fica no EP-004).
- Entregar o web Showcase em `web-leptos`: `/showcase` e `/showcase/{idea}` públicos; `/showcase/{idea}/edit` protegido.

A entrega é faseada (inside-out): US-030 (VOs/aggregate/seed) → US-031 (edição/publish) → US-032 (leitura pública) → US-033 (web) → fechamento.

## Capabilities

### New Capabilities
- `showcase`: vitrine pública das 20 ideias — seed idempotente, ciclo de vida/publish (README+demo), vínculo a projeto válido, leitura pública paginada/filtrada e edição protegida, com contrato REST/OpenAPI.

### Modified Capabilities
<!-- Nenhuma mudança de requisito: o Catalog apenas publica o port ProjectLookupPort (implementação), sem alterar comportamento de spec. -->

## Impact

- **Novo código**: `crates/api/src/modules/showcase/**`.
- **Catalog**: novo port publicado `ProjectLookupPort::project_exists` + adapter de leitura da tabela `projects` (sem vazar entidade cross-BC), espelhando DEC-013.
- **Migrations**: `0006_showcase_entries.sql`; seed versionado `seed/ideas.json` + runner de dev.
- **Router raiz** (`crates/api/src/lib.rs`): merge das rotas de showcase.
- **Web**: `crates/web-leptos/src/features/showcase/**` + rotas `/showcase*`.
- **Dependências**: utoipa/sqlx/axum já presentes; sem novas crates de infraestrutura.
- **Fora de escopo**: aggregator `/docs` e observability (EP-004); mobile Dioxus (R1).
