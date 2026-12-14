## Context

Ver `proposal.md` — Why. O EP-002 consolidou o padrão do monólito modular (`modules/<bc>/{domain,application,infrastructure,interfaces}`), portas com `async_trait`, `DomainResult`/`DomainErrors` (RN-008), migrations embutidas (`sqlx::migrate!`, PEND-006) e web Leptos consumindo a API por server fns (DEC-015). O Showcase (BC-02) é Supporting e depende do Catalog para validar `ProjectRef`.

## Goals / Non-Goals

**Goals:**
- Entregar o BC-02 Showcase com VOs validantes, aggregate e seed idempotente das 20 ideias.
- Leitura pública (galeria/detalhe) e edição protegida (DEC-018), preservando `{errors:[...]}`.
- Reutilizar o padrão de portas publicadas (Catalog expõe `ProjectLookupPort`).

**Non-Goals:**
- Aggregator `/docs` e observability (EP-004).
- Mobile Dioxus (R1).
- Eventos externos/broker: `ShowcaseEntryPublished` fica como struct interna (como DEC-017).
- Upload/gestão de imagens ou assets da vitrine.

## Decisions

- **Layout** `modules/showcase` espelha `modules/catalog`: `domain/{value_objects, showcase_entry, ports, events}`, `application/{dto, use cases, queries, test_support}`, `infrastructure/{sqlx_showcase_repository, sqlx_showcase_query}`, `interfaces/http/{routes, handlers}`.

- **VOs validantes** com `DomainResult` acumulando erros: `IdeaNumber` 1..=20; `IdeaTitle` 2..=120; `IdeaSummary` ≤500; `ReleaseTag` enum (`Mvp|R1..R4`); `ShowcaseStatus` (`Planned|InProgress|Done`); `DemoLink` opcional validado como `http(s)://host` (validação básica sem crate `url`); `ReadmeMarkdown` (não vazio quando `Done`); `ProjectRef = Option<ProjectId>`.

- **Aggregate `ShowcaseEntry`**: `create/update_content/change_status/link_project/unlink_project/publish`. `publish()` → `Done` exige README não vazio + demo link (DEC-014); `change_status(Done)` delega a mesma checagem para não burlar a invariante. Serialização/desserialização de enums via `as_str`/`parse` (como no Catalog).

- **Seed idempotente**: dataset versionado `seed/ideas.json` (20 entradas, `idea_number` único 1..20) validado por `ShowcaseSeedPolicy`/use case; persistência com `INSERT ... ON CONFLICT (idea_number) DO UPDATE` (`bulk_upsert_seed`). Runner de dev chama o seed no boot quando `SHOWCASE_SEED_ON_BOOT=1` (idempotente).

- **Integração Catalog**: `ProjectLookupPort::project_exists(id)` é publicada pelo **Catalog** (`catalog/domain/ports` + adapter sqlx consultando `projects`), e o Showcase (application) depende dela. Direção: showcase → catalog (Supporting usa o Core), sem vazar entidade `Project`.

- **Leitura CQRS**: `ListShowcaseQuery` (filtro release/status + paginação estável por `idea_number`) e `GetShowcaseEntryQuery` (por `idea_number`), com `Page<T>` próprio do showcae.

- **Autorização**: `GET /api/showcase` e `GET /api/showcase/{idea}` **públicos** (sem AuthUser); `PUT /api/showcase/{idea}` exige `AuthUser` (DEC-018), admin/member. 404 para `idea` inexistente; 400 `{errors:[...]}` para validação.

- **Migrations**: `0006_showcase_entries.sql` (`id`, `idea_number UNIQUE`, `title`, `summary`, `status`, `release`, `demo_link`, `readme_md`, `project_id`, timestamps + CHECKs de enum/tamanho).

- **Web**: feature `showcase` com server fns (`ApiResponse`) — `/showcase` e `/showcase/{idea}` públicos; `/showcase/{idea}/edit` protegido por `RequireAuth`. Erros preservados.

- **Faseamento**: US-030 (VOs/aggregate/seed) → US-031 (edição/publish + porta) → US-032 (leitura pública) → US-033 (web) → fechamento.

## Risks / Trade-offs

- **Validação de URL sem crate `url`** → Mitigação: validação básica `http(s)://host`; contrato documentado; trocar por `url` se necessário.
- **Seed no boot em produção** → Mitigação: seed só em dev (`SHOWCASE_SEED_ON_BOOT=1`); upsert idempotente.
- **Exposição pública** → Mitigação: endpoints públicos só leem campos da vitrine; edição exige Bearer.
- **Acoplamento showcase→catalog** → Mitigação: porta publicada pelo Catalog; nenhuma entidade cross-BC.
- **Conteúdo do dataset** → Mitigação: validação de `idea_number`/release no seed e testes.
