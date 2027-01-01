## Why

A vitrine pública `/showcase` é a principal porta de entrada para recrutadores, CTOs e clientes, mas hoje os cards levam a links de demonstração que podem não existir e a experiência é estática: sem mídia do sistema, sem descrição detalhada e sem prévia do destino do link. Isso enfraquece a percepção de qualidade do portfólio justamente no momento em que a IA e a stack Rust full-stack permitem uma vitrine mais imersiva, confiável e memorável.

## What Changes

- **Conteúdo rico por entrada do Showcase**: cada entrada passa a suportar galeria de mídias (fotos e vídeos curtos, com ordem, miniatura/poster, legenda e texto alternativo), descrição detalhada do sistema em Markdown, link de repositório (GitHub) e rótulo do link de demo; a API pública expõe esses dados e a edição (`PUT /api/showcase/{idea}`) aceita os novos campos com validação acumulada (`{ "errors": [...] }`) e limites configuráveis.
- **Links confiáveis**: links de demo/repositório só são renderizados quando configurados e válidos; entradas sem demo deixam de exibir links quebrados ("Demo em breve" em vez de URL inexistente).
- **Galeria imersiva (`/showcase`)**: cards modernos com mídia de capa, tilt/parallax e spotlight que segue o cursor, filtros em pills animadas e abertura de um modal (quick view) ao clicar no card — com carrossel de fotos/vídeos, descrição detalhada, links de site/GitHub e acesso à página completa da entrada.
- **Hover preview de links**: o link de demo exibe o título como texto e, ao passar o mouse/focar, abre um quadro flutuante (hover-card) com foto/vídeo do site, link do site e link do GitHub; o quadro permanece aberto enquanto o ponteiro está no link ou no quadro (safe hover/intent) e fecha ao sair, com suporte a teclado, toque e `prefers-reduced-motion`.
- **Edição administrativa** (`/showcase/{idea}/edit`): CRUD/reordenação de mídias, descrição detalhada, link de repositório e rótulo do demo, com pré-visualização e lista completa de erros, mantendo a edição protegida por autenticação.
- **UI/UX moderno e acessível**: tema escuro cinematográfico na vitrine, glassmorphism, gradientes animados, carrossel coverflow com arraste/inércia, micro-interações, foco visível, WCAG 2.2 AA e carregamento lazy de mídia.
- **Fora de escopo (roadmap futuro)**: upload binário/armazenamento de mídia (nesta entrega as mídias são URLs https ou caminhos estáticos versionados), galeria de mídias no mobile Dioxus, integração com provedor de IA em produção (geração automática de descrições/alt-text, busca semântica, chat por projeto) e geração de imagens OG.
- **Sugestões complementares registradas para depois**: IA assistiva na edição (sugerir descrição/alt-text/tags a partir do README e das mídias com aprovação humana), busca natural e filtros inteligentes na vitrine, tour guiado, prévia social (OG image) por entrada e métricas de engajamento da vitrine.

## Capabilities

### New Capabilities
<!-- nenhuma capability nova: a evolução pertence ao Showcase existente -->

### Modified Capabilities
- `showcase`: entradas passam a carregar galeria de mídias, descrição detalhada, link de repositório e rótulo de demo; contrato público de leitura e edição é estendido; a galeria web e o detalhe passam a oferecer modal imersivo com carrossel e hover preview de links com site e GitHub, sem links quebrados, com acessibilidade e performance definidas.

## Impact

- **Backend**: `crates/api/src/modules/showcase` (domain: VOs `MediaAsset`/`MediaGallery`/`DetailedDescription`/`RepositoryLink`/`DemoLinkLabel` e evolução do aggregate `ShowcaseEntry`; application: DTOs/queries/`UpdateShowcaseEntryUseCase`; infrastructure: repositórios sqlx; interfaces/http: `GET /api/showcase`, `GET /api/showcase/{idea}`, `PUT /api/showcase/{idea}`, OpenAPI `/docs`); nova migration `migrations/0011_showcase_media.sql` (colunas em `showcase_entries` + tabela `showcase_entry_media`); novas settings/limites em `crates/api/src/config.rs` (ex.: `SHOWCASE_MEDIA_MAX_ITEMS`).
- **Web**: `crates/web-leptos/src/features/showcase` (`domain`/`application`/`infrastructure`/`presentation`: novos modelos/DTOs, use cases e componentes `ShowcaseMediaModal`, `MediaCarousel`, `LinkPreviewPopover`, `ShowcaseCard`), `features/showcase/presentation/pages.rs`, `style/main.css` e possivelmente `public/showcase-media/` para mídias estáticas; `Cargo.toml` do web pode ganhar features `web-sys` (PointerEvent/KeyboardEvent/IntersectionObserver/HTMLDialogElement) e timers.
- **Contratos/Docs**: `openspec/specs/showcase/spec.md` (delta), `docs/planning/portfolio-base/backlog.md` (novo EP-108), `AGENTS.md` raiz e `crates/api`/`crates/web-leptos` após implementação.
- **Testes**: unitários domain/application ≥95% no `showcase`, `showcase_e2e.rs` estendido (mídia/descrição/repo/validações/401/400/404), testes de apresentação no web (estado do modal/carrossel/hover), `cargo fmt/clippy/test --workspace`, `cargo leptos build`, memory-check.
- **Sem impacto breaking**: campos novos são opcionais e omitidos preservam o valor atual; entradas existentes (1..24) continuam funcionando sem mídia (fallback visual); mobile Dioxus permanece compatível (ignora campos novos).
- **Skills consultadas no planejamento**: `req-ddd-modeling`, `req-agile-planning`; na implementação: `core-value-object-rs`, `core-entity-rs`, `core-repository-rs`, `core-dto-rs`, `core-use-case-rs`, `core-query-cqrs-rs`, `backend-data-rs`, `backend-controller-rs`, `api-docs-rs`, `config-sqlx-rs`, `frontend-entity-leptos`, `frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`, `frontend-form-leptos`, `test-unit-rs`, `test-e2e-rs`, `config-cicd-rs`.
