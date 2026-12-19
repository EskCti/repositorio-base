## 1. Setup, schema e domínio

- [x] 1.1 Adicionar dependências no `crates/api` (`axum` feature `multipart`, `csv`, `quick-xml`, `sha2`, `rust_decimal` e feature `rust_decimal` do `sqlx`; `rust_decimal` no workspace) e verificar `cargo build -p api`
- [x] 1.2 Criar `migrations/0007_bulk_jobs.sql` com `bulk_jobs`, `bulk_orders`, `bulk_order_items` e `bulk_row_errors` (índices/constraints do design) e verificar `cargo build -p api` + aplicação via `DATABASE_URL` (`sqlx::migrate!` no boot)
- [x] 1.3 Implementar `modules/bulk/domain`: VOs (`JobId`, `FileName`, `FileFormat`, `FileHash`, `RowNumber`, `OrderNumber`, `Branch`, `CustomerCode`, `StoreCode`, `IssueDate`, `OrderStatus`, `ProductCode`, `Description`, `Quantity`, `Money`), `BulkJob` (transições `start`/`record_progress`/`finish`/`fail`), `BulkOrder`, `BulkOrderItem`, `BulkRowError` e portas; verificar `cargo test -p api --lib bulk::domain`
- [x] 1.4 Implementar `BulkSettings` em `config.rs` (`BULK_MAX_FILE_BYTES`, `BULK_MAX_ROWS`, `BULK_WORKER_CONCURRENCY`, `BULK_SYNC_PROCESSING` com validação) e `BulkRuntime` no `AppState`, atualizando construtores de teste/E2E; verificar `cargo test -p api config` e `cargo build -p api`
- [x] 1.5 Implementar `CsvOrderParser` (cabeçalho, delimitador `,`/`;`, agrupamento por `numero+filial`) e `XmlOrderParser` (`quick-xml` streaming, rejeita `<!DOCTYPE>`/`<!ENTITY>`) atrás de `OrderFileParser`, com acúmulo de erros por linha, duplicidade e `BULK_MAX_ROWS`; verificar `cargo test -p api --lib bulk::infrastructure::parsers`
- [x] 1.6 Implementar repositórios sqlx (`SqlxBulkJobRepository`, `SqlxBulkOrderRepository`, `SqlxBulkRowErrorRepository`) com insert em lote, `ON CONFLICT`/idempotência, paginação/filtro e limpeza de filhos para reprocessamento; verificar `cargo test -p api --lib bulk::infrastructure` e, com `DATABASE_URL`, o fluxo de persistência

## 2. Aplicação, processamento e HTTP

- [x] 2.1 Implementar DTOs e use cases `CreateBulkJobUseCase` (validação de arquivo/formato/UTF-8, SHA-256, deduplicação), `GetBulkJobUseCase`, `ListBulkJobsUseCase` e `ListBulkJobErrorsUseCase` (paginação/filtro); verificar testes unitários com fakes
- [x] 2.2 Implementar `ProcessBulkJobUseCase` (parse streaming, validação por linha, inserts em chunks de 500, contadores/progresso, status final, limpeza de `content`, `Failed` para parse estrutural/limite); verificar testes unitários com repositórios fake
- [x] 2.3 Implementar `TokioBulkJobRunner` (semáforo por `worker_concurrency`, `enqueue` assíncrono, modo `sync_processing`, `recover_interrupted` no boot) e integrar em `main.rs`; verificar testes unitários do runner e `cargo build -p api`
- [x] 2.4 Adicionar `ApiError::PayloadTooLarge` (413) e expor `POST /api/bulk/jobs` (multipart + `DefaultBodyLimit`), `GET /api/bulk/jobs`, `GET /api/bulk/jobs/{id}` e `GET /api/bulk/jobs/{id}/errors` com `AuthUser`, envelope `{ "errors": [...] }` e anotações `utoipa`; merge no router raiz; verificar testes de handler/router
- [x] 2.5 Registrar handlers/DTOs do bulk no agregador OpenAPI (`openapi`) com `bearer_auth` e corpo multipart; verificar teste do JSON OpenAPI e `GET /docs`
- [x] 2.6 Adicionar contadores `bulk_jobs_total` e `bulk_rows_processed_total` ao registry de métricas, spans de tracing por job e testes de render; verificar `GET /metrics` exibindo os contadores após processamento

## 3. Web admin (Leptos)

- [x] 3.1 Criar `crates/web-leptos/src/features/bulk` (domain: `BulkJob`/`BulkRowError`/páginas/form; application: `IBulkApi` + use cases; infrastructure: `HttpBulkApi` com `#[server]` e multipart contra a API usando `bearer_auth`) e testes unitários dos modelos/use cases
- [x] 3.2 Implementar páginas `/bulk` (upload com `<input type="file">` lido via `FileReader` em wasm, lista paginada com status/progresso) e `/bulk/{id}` (detalhe com polling a cada 2s enquanto `Pending`/`Processing` e tabela paginada de erros), rotas protegidas por `RequireAuth` e item "Processamento em Lote" no menu; verificar `cargo leptos build`
- [x] 3.3 Cobrir componentes/use cases web com testes unitários e reexecutar `cargo build -p web-leptos` + `cargo leptos build` (SSR+hydrate) verdes

## 4. Testes E2E, docs e fechamento

- [x] 4.1 Criar `crates/api/tests/bulk_e2e.rs` (Postgres via `DATABASE_URL`, JWT HS256 via `JwtTokenIssuer`, `BulkSettings { sync_processing: true }`): 401, upload CSV 202, dedup 200, upload XML, `CompletedWithErrors` + erros paginados por linha, 400 formato inválido, 413 acima do limite, listagem/filtro, 404, paths em `/docs` e contadores em `/metrics`; verificar `DATABASE_URL=... cargo test -p api --test bulk_e2e`
- [x] 4.2 Atualizar `.env.example` (variáveis `BULK_*`), `AGENTS.md` (raiz/`crates/api`/`crates/web-leptos`), `docs/planning/portfolio-base/backlog.md` (registro do EP-102 concluído) e marcar as tasks deste arquivo
- [x] 4.3 Rodar o DoD completo: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (com `DATABASE_URL`), cobertura ≥95% domain+application (`cargo llvm-cov -p api --lib ... --fail-under-lines 95`), `bash scripts/check-memory-rs.sh`, `cargo leptos build` e `openspec validate ep-102-bulk-process --strict`
