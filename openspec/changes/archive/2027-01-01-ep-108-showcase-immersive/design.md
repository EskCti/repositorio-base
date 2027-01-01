## Context

Ver `proposal.md` — Why. Estado atual relevante:

- **BC-02 Showcase** (`crates/api/src/modules/showcase`) é um BC Supporting em Clean/Hexagonal: `domain` puro (`ShowcaseEntry` aggregate com `DemoLink`, `ReadmeMarkdown`, `ProjectRef`, `ShowcaseTrack`), `application` (DTOs, `SeedShowcaseUseCase`, `UpdateShowcaseEntryUseCase`, queries `ListShowcaseUseCase`/`GetShowcaseEntryUseCase`), `infrastructure` (repositório sqlx e read repository), `interfaces/http` (rotas públicas `GET /api/showcase`, `GET /api/showcase/{idea}` e protegida `PUT /api/showcase/{idea}`), migration `0006` + `0009` e seed idempotente `seed/ideas.json`.
- **Web** (`crates/web-leptos/src/features/showcase`) segue `domain/application/infrastructure/presentation`; `/showcase` renderiza cards simples que navegam para `/showcase/{idea}` e o detalhe mostra um `<a>` de demo quando `demo_link` existe. O crate é Leptos SSR + hydrate/wasm (sem framework JS externo), com `web-sys` restrito a features habilitadas no `Cargo.toml` e código de browser atrás de `cfg(target_arch = "wasm32")`.
- **Restrições**: RN-008 (lista completa de erros `{ "errors": [...] }`), DEC-015 (web consome API via HTTP, nunca domínio in-process), DEC-014 (`Done` exige README + demo link), sem storage de arquivos/upload no projeto, mobile Dioxus deve continuar compilando com o contrato aditivo.
- **Problema de UX atual**: `demo_link` pode apontar para URL inexistente e a galeria não tem mídia/descrição rica nem prévia do link, gerando a percepção de "site que não existe".

## Goals / Non-Goals

**Goals:**
- Estender o aggregate `ShowcaseEntry` e o contrato HTTP com galeria de mídias (fotos/vídeos curtos), descrição detalhada, `repo_link` e `demo_link_label`, mantendo validação acumulada e compatibilidade aditiva.
- Entregar galeria `/showcase` moderna com cards 3D/spotlight, modal imersivo (carrossel de mídias + descrição + links + deep link) e hover preview de links com permanência por intenção e suporte a site/GitHub.
- Garantir edição administrativa completa das novas informações, acessibilidade WCAG 2.2 AA, performance (mídia lazy, vídeo sem som/pausado) e `prefers-reduced-motion`.
- Manter cobertura ≥95% em domain+application do Showcase, E2E do fluxo crítico e DoD Rust verde.

**Non-Goals:**
- Upload binário/armazenamento de mídia (object storage) — nesta entrega apenas URLs `https` ou caminhos estáticos versionados em `public/`.
- Galeria de mídias no app mobile Dioxus (o contrato aditivo é ignorado por ele; sem breaking change).
- Integração real com provedor de IA, busca semântica, chat por projeto, geração de imagens OG ou analytics de engajamento — ficam registrados como sugestões de roadmap.
- Checagem ativa de disponibilidade de links externos (HEAD/GET em tempo real) — validação é sintática no backend; links ausentes não são renderizados.

## Decisions

### 1. Modelagem DDD: mídia como parte do aggregate `ShowcaseEntry` (BC Showcase)

- **Decisão**: `ShowcaseEntry` passa a conter `details_md: DetailedDescription`, `repo_link: Option<RepositoryLink>`, `demo_link_label: Option<DemoLinkLabel>` e `media: MediaGallery` (coleção ordenada de `MediaAsset`). A galeria é parte do agregado (não um BC/agregado separado) e é substituída atomicamente por `replace_media`/`change_*` com validação acumulada em `DomainErrors` (RN-008).
- **VOs novos** em `domain/value_objects.rs` (seguindo `core-value-object-rs`):
  - `MediaKind` (`Photo` | `Video`);
  - `MediaUrl` — `https://...` ou caminho estático absoluto iniciado por `/` (rejeita `//`, esquema relativo e `..` em qualquer segmento; tamanho ≤ 2048);
  - `MediaAltText` (obrigatório, 1..=200 caracteres, trim);
  - `MediaCaption` (opcional, ≤300 caracteres);
  - `MediaThumbnailUrl` (opcional para foto; **obrigatório para vídeo** — pôster);
  - `MediaAsset` (id/posição + kind + url + thumbnail + alt + caption) e `MediaGallery` (0..=`SHOWCASE_MEDIA_MAX_ITEMS`, default 8; posições normalizadas 0..N-1; unicidade de posição; erros acumulados de todos os itens);
  - `DetailedDescription` (Markdown, ≤ 10.000 caracteres, vazio permitido);
  - `RepositoryLink` (URL `http`/`https`, reutiliza a validação de `DemoLink` sem a regra de publish);
  - `DemoLinkLabel` (1..=120 caracteres quando informado).
- **Métodos do aggregate**: `change_details`, `change_repo_link`, `change_demo_link_label`, `replace_media`; invariantes existentes preservadas (`publish` continua exigindo README + demo link; `track` imutável).
- **Limites configuráveis**: `ShowcaseSettings`/`ShowcaseMediaSettings` em `crates/api/src/config.rs` com `SHOWCASE_MEDIA_MAX_ITEMS` (default 8) e `SHOWCASE_MEDIA_MAX_URL_LEN` (default 2048), injetados no repositório/use case via composition root (sem constante mágica no domínio).
- **Alternativas consideradas**:
  - *Coluna JSONB em `showcase_entries`*: mais simples, mas dificulta constraints/ordenação/consulta de capa e validação relacional; rejeitado.
  - *Agregado `ShowcaseMedia` separado*: fragmenta invariantes (limite/ordem/publish) e adiciona repositório extra sem ganho; rejeitado.

### 2. Persistência aditiva e seed preservado

- **Migration `migrations/0011_showcase_media.sql`** (dono: BC Showcase):
  - `ALTER TABLE showcase_entries ADD COLUMN details_md TEXT NOT NULL DEFAULT ''`, `ADD COLUMN repo_link TEXT`, `ADD COLUMN demo_link_label TEXT` (com checks de tamanho);
  - `CREATE TABLE showcase_entry_media (id UUID PK, idea_number SMALLINT NOT NULL REFERENCES showcase_entries(idea_number) ON DELETE CASCADE, position SMALLINT NOT NULL, kind TEXT NOT NULL CHECK (kind IN ('Photo','Video')), url TEXT NOT NULL, thumbnail_url TEXT, alt_text TEXT NOT NULL, caption TEXT, created_at TIMESTAMPTZ NOT NULL DEFAULT now(), UNIQUE (idea_number, position), CHECK (kind <> 'Video' OR thumbnail_url IS NOT NULL))`;
  - índice `(idea_number, position)`.
- **Persistência**: `ShowcaseEntryRepository::save` grava a entrada e substitui a coleção de mídias na mesma transação (delete+insert por `idea_number`); `ShowcaseReadRepository` faz `LEFT JOIN`/segunda query por `idea_number` para montar o detalhe e a capa/contagem no card (sem join cross-BC).
- **Seed**: `bulk_upsert_seed` continua idempotente e MUST NOT limpar `details_md`, `repo_link`, `demo_link_label` nem mídias de entradas existentes; entradas novas nascem com defaults vazios. Nenhuma mídia fictícia é adicionada ao seed (evita links inexistentes).
- **Rollback**: migration reversível por `DROP TABLE showcase_entry_media` e `DROP COLUMN` das três colunas; dados antigos permanecem funcionais.

### 3. Contrato HTTP aditivo e validação

- `GET /api/showcase` (`ShowcaseCardDTO`) ganha `cover_media_url: Option<String>` (primeira foto ou pôster do primeiro vídeo) e `media_count: u32`; demais campos inalterados.
- `GET /api/showcase/{idea}` (`ShowcaseEntryOutDTO`/detalhe) ganha `details_md`, `repo_link`, `demo_link_label` e `media: Vec<MediaAssetDTO>` (ordenada por `position`).
- `PUT /api/showcase/{idea}` (`ShowcaseEntryInDTO`) aceita `details_md`, `repo_link`, `demo_link_label`, `media` com a mesma semântica existente: **campo omitido preserva o valor atual; string vazia limpa; lista vazia limpa a galeria**. Validação acumulada retorna 400 `{ "errors": [...] }`; sem token 401; ideia inexistente 404. Sem novos endpoints.
- OpenAPI `/docs` (`utoipa`) atualizado com os novos DTOs/campos; tag `showcase` existente. Sem impacto em telemetria obrigatória (spans/métricas atuais continuam; opcionalmente registrar contagem de mídias no span existente, sem nova métrica obrigatória).

### 4. Web Leptos: camadas puras + componentes de apresentação

- **Domain/application (puros, testáveis)**: estender DTOs espelho (`ShowcaseCard`, `ShowcaseDetail`, `ShowcaseForm`) com `MediaKind`, `MediaAssetForm/View`, `details_md`, `repo_link`, `demo_link_label`, `cover_media_url`, `media_count`; adicionar máquinas de estado puras em `domain`/`application` para: (a) carrossel (`CarouselState`: índice atual, total, próxima/anterior com wrap, mídia ativa, autoplay/pausado) e (b) hover preview (`HoverPreviewState`: Closed/Pending/Open/Closing com delays de intenção 150ms e saída 200ms, cancelamento ao entrar no painel) e (c) editor de mídias (adicionar/remover/mover cima/baixo/normalizar posições). Nenhuma dessas regras em componentes.
- **Infrastructure**: `HttpShowcaseApi` estendido para serializar/desserializar os novos campos e preservar `{errors:[...]}`; chamadas existentes continuam.
- **Presentation (componentes)**:
  - `ShowcaseGalleryPage`: mantém filtros (pills segmentadas animadas com indicador deslizante) e grid `bento`/responsivo; cards viram `ShowcaseCard` com mídia de capa (`loading="lazy"`), tilt 3D + spotlight que segue o cursor via CSS custom properties `--mx/--my` atualizadas em `pointermove` (somente wasm), borda gradiente, pills de status/release/trilha e `prefers-reduced-motion`.
  - **Modal imersivo** (`ShowcaseMediaModal`): aberto pelo clique no card; fonte de verdade do estado aberto é o query param `?quadro={idea}` via `leptos_router` (deep link, refresh e histórico funcionam no SSR/hydrate); fechamento navega para `/showcase` (Esc, clique no backdrop, botão). Contém `MediaCarousel` (coverflow 3D com arraste/pointer events + inércia, setas, thumbnails, dots, contador, vídeo `<video muted loop playsinline preload="metadata">` pausado ao fechar/ocultar, foto com zoom), descrição detalhada (Markdown seguro/renderizado como texto formatado sem HTML arbitrário), links de demo/GitHub e link "Ver página completa" → `/showcase/{idea}`. Fallback visual para entrada sem mídia. Acessibilidade: `role="dialog" aria-modal="true" aria-labelledby`, focus trap, restauração de foco ao card de origem, `Esc`, setas do teclado.
  - **Hover preview** (`LinkPreviewPopover`): o link de demo exibe `demo_link_label` ou o título da entrada; `pointerenter`/`focus` agenda abertura (150ms) e abre um painel flutuante ancorado (posicionado próximo ao trigger, flip vertical/horizontal conforme viewport) com mídia do site (capa/foto ou vídeo curto mudo/loop), título, resumo, botão "Abrir site" (`demo_link`) e botão "GitHub" (`repo_link`) — omitindo botões/links ausentes. O painel usa wrapper com "safe bridge" sem gap e listeners de `pointerenter`/`pointerleave` no trigger e no painel: entrar no painel cancela o fechamento; sair de ambos agenda fechamento (200ms); `Esc` fecha e devolve foco. Em toque, `click` alterna o painel; em teclado, foco abre e `Tab` alcança os links do painel. Vídeo só toca enquanto aberto; com `prefers-reduced-motion` mostra pôster/estático.
  - **Edição** (`ShowcaseEditPage`): campos de descrição detalhada, link de repositório e rótulo de demo + editor de mídias (lista ordenável com subir/descer/remover, seletor Photo/Video, campos URL/thumbnail/alt/caption, pré-visualização segura para URLs `https`/`/`). Exibe lista completa de erros (topo + por campo), mantém foco/erros associados e só habilita salvar com sessão válida (`RequireAuth`). Validações de apresentação não substituem o backend (DEC-015).
  - **CSS/Tailwind v4** em `style/main.css`: keyframes de aurora/gradiente, tilt/spotlight, fade/scale do modal, shimmer de skeleton, estilos de reduced-motion (`@media (prefers-reduced-motion: reduce)`), sem JavaScript externo.
- **Dependências**: adicionar features `web-sys` necessárias (`PointerEvent`, `MouseEvent`, `KeyboardEvent`, `DomRect`, `HtmlVideoElement`, `HtmlDialogElement` se usar `<dialog>`, `Node`, `FocusOptions`/`HtmlElement.focus`) e timers do próprio Leptos/`gloo-timers` apenas em `cfg(target_arch = "wasm32")`; SSR não acessa `window`/`document` em render inicial.
- **Alternativas consideradas**: biblioteca de carrossel/JS externa (Swiper/Embla) — rejeitada por peso, bundling e SSR/wasm; CSS scroll-snap puro — usado como fallback/progressive enhancement, mas insuficiente para inércia/coverflow e controle de vídeo, então a interação é em Rust/wasm com transforms CSS.

### 5. Mídia estática e "links confiáveis"

- Aceitar URLs externas `https` (CDN/YouTube-like não; vídeo direto mp4/webm ou imagem) ou caminho estático `/showcase-media/{idea}/arquivo.webp|mp4`, com arquivos versionados em `crates/web-leptos/public/showcase-media/` (servidos pelo Leptos). O editor mostra dica de formato/tamanho recomendado (fotos WebP/AVIF ≤ 400 KB, vídeos curtos ≤ 6 s/≤ 3 MB, poster obrigatório).
- Nenhum link é renderizado se o campo estiver ausente; sem `demo_link`, mostra badge "Demo em breve" no detalhe/modal; sem `repo_link`, oculta o botão GitHub. Não há validação de disponibilidade em tempo real (evita SSRF/latência); o admin corrige URLs inválidas na edição.
- **Sugestões de design moderno complementares** (registradas para execução incremental): filtros em pills com indicador animado; busca instantânea/command palette (`Ctrl/Cmd+K`) para pular para uma ideia; scroll reveal com `animation-timeline: view()` e fallback; skeleton shimmer; spotlight no card; cursor magnético leve; carrossel com progresso e thumbnails; glassmorphism no modal; transições de página com View Transitions API (progressive enhancement); OG image dinâmica por entrada (futuro).
- **Sugestões com IA (roadmap, fora do escopo)**: porta `ShowcaseContentAssistantPort` com adapter de LLM (OpenRouter/DeepSeek) admin-only para rascunhar `details_md`, alt-text/legendas e tags a partir do README/mídias com aprovação humana; busca semântica/linguagem natural sobre o portfólio com embeddings; chat RAG por projeto (ideia #7 do portfólio); checklist automático de qualidade de mídia (detecta entrada sem capa/descrição/links); geração de imagem OG e resumo para compartilhamento. Essas ideias não entram nesta entrega para não introduzir segredos/provedor externo nem custo/latência no caminho público.

### 6. Arquitetura e skills consultadas

- Direção de dependências respeitada: `domain` sem Axum/sqlx/Leptos; `application` orquestra ports; `infrastructure` implementa sqlx/HTTP; `interfaces/http` e `presentation` são finas. Erros via `shared_kernel::DomainResult`/`DomainErrors` (RN-008).
- **Skills consultadas**: `req-ddd-modeling`, `architecture-assessment`, `req-agile-planning`, `core-value-object-rs`, `core-entity-rs`, `core-repository-rs`, `core-dto-rs`, `core-use-case-rs`, `core-query-cqrs-rs`, `backend-data-rs`, `backend-controller-rs`, `api-docs-rs`, `config-sqlx-rs`, `frontend-entity-leptos`, `frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`, `frontend-form-leptos`, `test-unit-rs`, `test-e2e-rs`, `config-cicd-rs`.
- **Overrides de convenção**: manter `crates/web-leptos` sem dependências de servidor no alvo wasm (padrão do crate); mídias não são baixadas/validadas por rede; não criar BC novo nem migration fora do dono Showcase; atualizar `AGENTS.md` raiz + `crates/api` + `crates/web-leptos` ao final.

## Risks / Trade-offs

- **[Vídeos externos pesados/quebrados degradam a vitrine]** → recomendações de formato/tamanho no editor, `preload="metadata"`/lazy, poster obrigatório, validação sintática e fallback visual; sem autoplay fora do modal/preview.
- **[Hover preview "fecha sozinho" ao mover o mouse para o quadro]** → wrapper trigger+painel contíguo ("safe bridge") + atraso de saída 200ms + cancelamento em `pointerenter` do painel; testar com distâncias/touch.
- **[SSR/hydration quebra por acesso a `window`/timers no render]** → código de browser só em handlers/`Effect` e atrás de `cfg(target_arch = "wasm32")`; validar com `cargo leptos build` (SSR + wasm).
- **[Mudanças no contrato quebram mobile ou edições existentes]** → campos opcionais com defaults, semântica "omitido preserva" e E2E/regressão de `showcase_e2e` + build do workspace/mobile.
- **[Seed sobrescrever mídias editadas]** → `bulk_upsert_seed` não toca nas novas colunas/tabela; teste de re-seed preservando conteúdo.
- **[Complexidade visual/acessibilidade]** → separar estado puro (testável) da apresentação, checklist WCAG 2.2 AA (foco, teclado, alt, contraste, reduced-motion), testes de render/comportamento onde houver suporte.
- **[Links inexistentes continuarem aparecendo]** → UI só renderiza links presentes; entrada sem demo mostra fallback; documentar operação de cadastro de mídia/links no editor.

## Migration Plan

1. Aplicar migration `0011_showcase_media.sql` no boot (aditiva, defaults preservam as 24 entradas).
2. Deploy da API (contrato aditivo) antes do web; verificar `/docs` e `GET /api/showcase/{idea}`.
3. Deploy do web com fallback para entradas sem mídia/descrição; cadastrar mídias/links reais via `/showcase/{idea}/edit` (ou arquivos em `public/showcase-media/`).
4. Rollback: reverter deploy do web e, se necessário, `DROP TABLE showcase_entry_media` + `DROP COLUMN details_md, repo_link, demo_link_label`; nenhum dado existente depende das novas colunas.

## Open Questions

- Nenhuma bloqueante para o escopo acima. Ficam para decisão futura (fora do EP-108): provedor/credenciais de IA para autoria assistida, upload de mídia para object storage e estratégia de analytics da vitrine.
