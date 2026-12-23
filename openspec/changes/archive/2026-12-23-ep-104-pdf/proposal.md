## Why

O R1 já entregou Gateway (EP-101), Bulk Process (EP-102) e Feature Flags (EP-103), mas a ideia #15 — **Gerador de PDF de alta performance** — ainda não existe. Ela é a vitrine de geração de documentos em escala no Portfolio Hub: demonstrar um writer PDF próprio (sem crate pesado), renderização em streaming página a página com memória limitada, validação acumulada de conteúdo e download autenticado tanto pela API quanto pelo web admin.

## What Changes

- Criar o módulo `crates/api/src/modules/pdf` (domain/application/infrastructure/interfaces) como módulo de vitrine do R1 (não é BC do catálogo), **sem persistência própria** (nenhuma migration ou tabela nova).
- Modelar o conteúdo de relatório no domínio com VOs e aggregate validando de forma acumulada (RN-008/RN-009):
  - `ReportTitle` (2..=120), `ReportSubtitle` opcional (≤200), `SectionHeading` (1..=120), `ParagraphText` (1..=2000);
  - `ReportTable` com cabeçalhos (1..=6) e linhas (células ≤200), com limites totais configuráveis de seções e linhas;
  - `PdfReport` (título, subtítulo, seções, metadados `generated_by`/`generated_at`, template `Portfolio`/`Custom`), cada seção com ao menos um parágrafo ou tabela.
- Implementar um writer PDF 1.4 próprio em Rust puro (sem crate de PDF):
  - A4 retrato (595×842 pt), margens fixas, fontes built-in Helvetica/Helvetica-Bold com encoding WinAnsi/Latin-1;
  - quebra automática de página, word wrap de parágrafos e células de tabela, cabeçalho e rodapé com título e número da página;
  - objetos emitidos sequencialmente com offsets da tabela `xref` calculados durante a emissão; `/Pages` e `xref`/`trailer` são emitidos ao final, permitindo **streaming real** sem bufferizar o documento inteiro;
  - coalescência de bytes em chunks de tamanho configurável (`PDF_CHUNK_BYTES`) para reduzir overhead da resposta.
- Expor endpoints autenticados por Bearer JWT (`AuthUser`), acessíveis a qualquer usuário autenticado (sem RBAC admin-only):
  - `GET /api/pdf/reports/portfolio?status=...` — monta um relatório do portfólio (resumo de saúde + tabela de projetos) a partir das portas de leitura publicadas pelo Catalog, filtrando opcionalmente por status, e responde em streaming.
  - `POST /api/pdf/reports/custom` — recebe um relatório estruturado em JSON (título, subtítulo, seções com parágrafos e tabelas), valida acumuladamente e responde em streaming.
  - Ambos respondem `Content-Type: application/pdf`, `Content-Disposition: attachment; filename="..."`, `Cache-Control: no-store` e `X-Content-Type-Options: nosniff`; validações inválidas retornam 400 no envelope `{ "errors": [...] }`, sem token 401.
- Adicionar `PdfSettings` ao `Settings`/`AppState` (`PdfRuntime`): `PDF_MAX_SECTIONS` (default 50), `PDF_MAX_ROWS` (default 1000, total de linhas de tabela no relatório) e `PDF_CHUNK_BYTES` (default 8192), todas positivas; documentar em `.env.example`.
- Adicionar contadores Prometheus `pdf_documents_generated_total{template,status}` e `pdf_bytes_generated_total{template}` em `/metrics`, span `pdf_generate` com `template`/`status`/`pages`/`bytes` e documentação dos endpoints no agregador OpenAPI `/docs` (utoipa, `bearer_auth`, resposta binária `application/pdf`).
- Adicionar superfície web admin em Leptos:
  - `/pdf` protegido por sessão: gerar/baixar o "Relatório do Portfólio" (filtro opcional de status) e montar um relatório customizado (título, subtítulo, seções com parágrafos e tabela) com download no browser;
  - feature `features/pdf` (`domain/application/infrastructure/presentation`) com `HttpPdfApi` via `#[server]` e decodificação base64 para `Blob` no wasm;
  - item "PDF" no shell admin.
- Adicionar testes unitários (VOs/aggregate/limites, layout/wrap/paginação, estrutura PDF/xref/offsets, streaming em chunks limitados, métricas, use cases com fakes) e E2E (`pdf_e2e.rs` com Postgres/JWT HS256 para o relatório de portfólio; cenários custom sem tocar o banco): 401, 400 acumulado, PDF de portfólio/status inválido, PDF customizado, headers, determinismo, `/docs` e `/metrics`.

## Capabilities

### New Capabilities
- `pdf`: geração de relatórios PDF em streaming de baixo consumo de memória, com conteúdo customizado ou derivado do portfólio, API autenticada, métricas/OpenAPI e superfície web admin de download.

### Modified Capabilities
<!-- Nenhum requisito de Identity/Catalog/Showcase/Gateway/Bulk/Feature Flags/OpenAPI/Observability muda; o módulo apenas reutiliza auth, portas de leitura do Catalog, docs e telemetria. -->

## Impact

- **Novo código**: `crates/api/src/modules/pdf/**`.
- **Banco**: nenhuma migration ou tabela nova; o relatório de portfólio apenas lê via portas do Catalog (`ProjectReadRepository`, `HealthReadRepository`).
- **Dependências**: `futures-util` (streaming de `Body`) e `base64` (download no web) adicionadas ao workspace; features `web-sys` de `Blob`/`Url`/`HtmlAnchorElement`/`Document`/`Element` no alvo wasm do `web-leptos`. Sem crate de PDF.
- **Config/AppState**: `PdfSettings` em `crates/api/src/config.rs` e `PdfRuntime` no `AppState` (atualização dos construtores de teste/E2E); `.env.example` com `PDF_MAX_SECTIONS`, `PDF_MAX_ROWS` e `PDF_CHUNK_BYTES`.
- **Router/OpenAPI/telemetria**: merge das rotas, registro no `openapi` e novos contadores no registry de métricas.
- **Web**: `crates/web-leptos/src/features/pdf/**`, rota `/pdf` em `app.rs` e item no `shell_navigation`.
- **Testes/CI**: unitários no módulo + `crates/api/tests/pdf_e2e.rs`; gate de cobertura inclui `pdf` no regex de exclusão de infraestrutura/interfaces.
- **Docs**: `AGENTS.md` (raiz/`crates/api`/`crates/web-leptos`), `backlog.md` (registro do EP-104 concluído) e `seed/ideas.json` (status da ideia #15 ao concluir).
- **Fora de escopo**: imagens/logo, fontes embutidas, assinatura digital, PDF/A, compressão/criptografia de streams, geração assíncrona em lote, armazenamento de PDFs gerados, renderização de HTML/Markdown arbitrário, templates do Protheus e paginação com total de páginas no rodapé (streaming single-pass).
