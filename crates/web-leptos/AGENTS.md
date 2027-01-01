# AGENTS.md — `crates/web-leptos`

## Papel
Web admin em **Leptos SSR** (`:3000`) — consome a API Axum via HTTP (DEC-015/PEND-007),
nunca chama o domínio in-process.

## Estado atual
Bootstrap + **shell admin** (sidebar colapsável, topbar, rodapé) com Tailwind v4:
- **EP-002 Catalog (US-027)**: `/` (dashboard de saúde), `/projects`, `/projects/new`,
  `/projects/:id`(e `/edit`), `/teams`, `/teams/new`, `/teams/:id/edit`, `/technologies`
  em `features/catalog` (server fns + `ApiResponse`, erros `{errors:[...]}`).
- **EP-001 Identity (US-014)**: `/login`, `/logout`, `/users`, `/users/new`,
  `/users/:id/role`, `/profile`, `/profile/password` em `features/identity`
  (session em `localStorage`, guards de rota/RBAC no cliente, erros `{errors:[...]}`).
- **EP-003 Showcase (US-033)**: `/showcase`, `/showcase/:idea` (públicos) e
  `/showcase/:idea/edit` (protegido por `RequireAuth`) em `features/showcase`
  (server fns + `ApiResponse`, erros `{errors:[...]}`). Pós-EP-106: galeria com 24 entradas
  e filtro de trilha (`Portfolio`/`Protheus`), detalhe exibindo `track`.
- **EP-106 Trilha Modernização Protheus (complemento)**: `/protheus` público em
  `features/protheus` (`domain`/`application`/`infrastructure` server fn pública
  `GET /api/protheus-track` sem Bearer/`presentation`) com 4 passos problema → método → prova,
  prova viva (contrato/idempotência/erro fiscal), aviso de `Unavailable` e links para
  `/showcase/{idea}` e `/docs`; item "Trilha Protheus" no menu.
- **EP-102 Bulk Process (R1)**: `/bulk` (upload multipart with `FileReader` wasm + listagem
  paginada/filtro) e `/bulk/:id` (detalhe com polling de 2s enquanto `Pending`/`Processing` e
  tabela paginada de erros), protegidos por `RequireAuth`, em `features/bulk`; item
  "Processamento em Lote" no menu.
- **EP-103 Feature Flags (R1)**: `/flags` (listagem paginada com filtros de ambiente/status/busca
  e formulário de criação) e `/flags/:id` (edição de nome/descrição/toggle/rollout/allowlist,
  arquivamento, histórico de auditoria paginado e simulador de avaliação por subject), protegidos
  por `RequireAuth`, em `features/flags`; item "Feature Flags" no menu.
- **EP-104 PDF (R1)**: `/pdf` (relatório do portfólio com filtro de status e formulário de
  relatório customizado com seções/parágrafos/tabela), protegido por `RequireAuth`, em
  `features/pdf`; download no browser via `Blob`/object URL (wasm) e item "PDF" no menu.
- **EP-105 Observability (R1)**: `/observability` (painel protegido por `RequireAuth` com status
  do health, requisições/erros, taxa de erro, latência média/p95 do histograma, requisições em
  voo, tabela por rota/status e contadores de negócio) em `features/observability` (parser
  Prometheus puro no domínio + use case + server fn `/health` e `/metrics`); botão "Atualizar" e
  item "Observabilidade" no menu.
- **EP-107 Precificador ML (MVP nº 1, complemento)**: `/pricing` (painel/lista de margens
  com filtros, paginação e estado vazio), `/pricing/offers/new` (criação), `/pricing/offers/:id`
  (detalhe/edição, cálculo, simulação e divergências), `/pricing/import` (upload/colagem CSV e
  relatório de erros) e `/pricing/divergences` (filtros por severidade/tipo), protegidos por
  `RequireAuth`, em `features/ml_pricing` (`domain/application/infrastructure/presentation`);
  helper de R$/percentual sem `f64`; item "Precificador" no menu.
- **EP-108 Showcase imersivo (complemento R1)**: `features/showcase/presentation/components.rs`
  com `ShowcaseCard` (tilt/spotlight, capa lazy, badges e fallback), `ShowcaseMediaModal` +
  `MediaCarousel` (fotos/vídeos mudos/loop, arraste/inércia, setas/thumbnails/dots, foco
  preso/restaurado, `Esc`, vídeo pausado ao fechar), `LinkPreviewPopover` (hover/focus com
  intenção 150ms, safe bridge, fechamento 200ms/`Esc`, toque, site/GitHub, vídeo mudo/loop) e
  `MediaEditor`; galeria `/showcase` com `?quadro={idea}` sincronizado via router, filtros em
  pills, skeletons e loading/erro; detalhe `/showcase/:idea` com mídias/descrição/links; edição
  protegida `/showcase/:idea/edit` com previsualização e erros completos; `domain/state.rs` com
  máquinas puras `CarouselState`/`HoverPreviewState`/`MediaEditorState`; CSS aurora/glassmorphism
  em `style/main.css` com `prefers-reduced-motion`.
- `/examples` (placeholder).
- Config: `API_BASE_URL` (default `http://localhost:4000`) em `shared/config.rs`.

## Stack e versões
Rust 2021 · Leptos 0.7 (SSR) · leptos_axum 0.7 (axum 0.7) · leptos_router/leptos_meta 0.7 ·
Tailwind CSS v4 (`@tailwindcss/cli`).

## Layout
```
src/
├── main.rs          # shell SSR (leptos_axum)
├── app.rs           # Router + AdminShell + rotas
├── components/      # app_footer, sidebar_menu
├── layouts/         # admin_shell
├── pages/           # dashboard, examples, placeholder
├── features/
│   ├── identity/    # EP-001: domain/application/infrastructure/presentation
│   ├── catalog/     # EP-002: domain/application/infrastructure/presentation
│   ├── showcase/    # EP-003: domain/application/infrastructure/presentation
│   ├── bulk/        # EP-102: domain/application/infrastructure/presentation
│   ├── flags/       # EP-103: domain/application/infrastructure/presentation
│   ├── pdf/         # EP-104: domain/application/infrastructure/presentation
│   ├── ml_pricing/  # EP-107: domain/application/infrastructure/presentation (/pricing)
│   ├── protheus/    # EP-106: domain/application/infrastructure/presentation (/protheus)
│   └── observability/ # EP-105: domain (parser Prometheus/summary), application, infrastructure, presentation
└── shared/          # config (API_BASE_URL), shell_navigation
style/main.css       # Tailwind v4 (input)
```

**cargo-leptos**: a configuração fica em `Cargo.toml` da raiz, seção
`[[workspace.metadata.leptos]]` (cargo-leptos 0.3+). Dependências de servidor
(axum/tokio/reqwest/leptos_axum) são `cfg(not(target_arch = "wasm32"))`; `uuid`
usa a feature `js` no wasm — necessário para o bundle hydrate.

## Comandos
```bash
npm install
npm run build:css        # style/main.css → style/output.css
npm run watch:css        # dev
cargo leptos watch       # SSR :3000 (ssr + hydrate/wasm)
cargo leptos build       # valida os dois alvos (SSR + wasm)
cargo build -p web-leptos
```

## Definição de pronto
- `cargo leptos build` verde (SSR + hydrate/wasm) e `cargo build -p web-leptos`.
- Shell renderiza em SSR via `cargo leptos watch`.
- Sem regra de negócio em componentes; use cases em `features/<bc>/application`.

## Convenções
- Repositórios HTTP em `features/<bc>/infrastructure` com `reqwest`, apontando `API_BASE_URL`.
- Preservar `{ "errors": [...] }` do backend (RN-008) na UI.
- CSS **não** bloqueia `cargo build`; gerar com `npm run build:css`.

## Skills aplicáveis
`config-project-leptos`, `config-shared-web-leptos`, `frontend-entity-leptos`,
`frontend-usecase-leptos`, `frontend-repository-leptos`, `frontend-page-leptos`,
`frontend-form-leptos`.
