## Why

O R1 já entregou o Gateway (EP-101), mas a ideia #11 — **Processamento massivo CSV/EDI/XML** — ainda não existe. Ela é a vitrine de ingestão em lote do Portfolio Hub: demonstrar parsing streaming, processamento assíncrono desacoplado do request HTTP, idempotência, validação com relatório completo de erros por linha, persistência em lote e observabilidade — padrões que o catálogo do MVP não exercita.

## What Changes

- Criar o módulo `crates/api/src/modules/bulk` (domain/application/infrastructure/interfaces) como módulo de vitrine do R1 (não é BC do catálogo).
- Expor endpoints protegidos por Bearer JWT (reutilizando `AuthUser` do Identity):
  - `POST /api/bulk/jobs` — upload `multipart/form-data` de um arquivo CSV **ou** XML de pedidos (202 ao criar; 200 com job existente em caso de deduplicação).
  - `GET /api/bulk/jobs` — listagem paginada com filtro por status.
  - `GET /api/bulk/jobs/{id}` — detalhe com contadores e timestamps.
  - `GET /api/bulk/jobs/{id}/errors` — relatório paginado de erros por linha.
- Processar o lote de forma **assíncrona in-process** (task Tokio + semáforo de concorrência), com estados `Pending → Processing → Completed | CompletedWithErrors | Failed` e progresso persistido.
- Implementar parsers **streaming** de pedidos:
  - CSV com cabeçalho `numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario` (uma linha por item, agrupadas por `numero+filial`; delimitador `,` ou `;` detectado no cabeçalho).
  - XML `<pedidos><pedido ...><itens><item .../></itens></pedido></pedidos>` (contrato em `design.md`).
- Validar cada linha acumulando **todos** os erros (RN-008), persistir pedidos/itens válidos em lote e registrar erros com `row_number`, campo e mensagem.
- Garantir **idempotência** por uploader via SHA-256 do conteúdo: reenvio idêntico retorna o job existente sem reprocessar.
- Persistir jobs, pedidos, itens e erros em schema próprio do módulo (`bulk_*`) via migration `0007_bulk_jobs.sql`.
- Adicionar `BulkSettings` (tamanho máximo de arquivo, máximo de linhas, concorrência de workers, processamento síncrono para testes) ao `AppState`/`Settings`.
- Adicionar métricas manuais ao `/metrics` (`bulk_jobs_total`, `bulk_rows_processed_total`) e spans de tracing por job.
- Documentar os endpoints no agregador OpenAPI `/docs` (utoipa, `bearer_auth`).
- Adicionar superfície web admin em Leptos:
  - `/bulk` — upload de arquivo + listagem de jobs com status/progresso.
  - `/bulk/{id}` — detalhe do job, progresso com polling e tabela paginada de erros.
  - Item "Processamento em Lote" no shell admin.
- Adicionar testes unitários (VOs, parsers CSV/XML, validação, serviço de processamento, repositórios in-memory/fakes) e E2E (`bulk_e2e.rs` com Postgres, processamento síncrono, JWT HS256): 401, upload CSV válido, upload XML válido, erros por linha, idempotência, 413/400, listagem/detalhe/erros, paths em `/docs` e métricas em `/metrics`.

## Capabilities

### New Capabilities
- `bulk-process`: ingestão assíncrona e idempotente de arquivos CSV/XML de pedidos, com validação por linha, relatório completo de erros, consulta de jobs e métricas.

### Modified Capabilities
<!-- Nenhum requisito de Identity/Catalog/Showcase/Gateway/OpenAPI/Observability muda; o módulo apenas reutiliza auth, docs e telemetria. -->

## Impact

- **Novo código**: `crates/api/src/modules/bulk/**`.
- **Banco**: migration `migrations/0007_bulk_jobs.sql` (`bulk_jobs`, `bulk_orders`, `bulk_order_items`, `bulk_job_errors`; ownership do módulo, sem FK para outros BCs).
- **Config/AppState**: `BulkSettings` em `crates/api/src/config.rs` e `AppState` (atualização dos construtores de teste/E2E); `.env.example` com `BULK_MAX_FILE_BYTES`, `BULK_MAX_ROWS`, `BULK_WORKER_CONCURRENCY`, `BULK_SYNC_PROCESSING`.
- **Router/OpenAPI/telemetria**: merge das rotas, registro no `openapi` e novos contadores no registry de métricas.
- **Dependências**: `axum` com feature `multipart`, `csv`, `quick-xml` e `sha2` no `crates/api`; `web-sys` (features de arquivo/leitura) no `web-leptos`.
- **Web**: `crates/web-leptos/src/features/bulk/**`, rotas e item de navegação.
- **Testes**: unitários no módulo + `crates/api/tests/bulk_e2e.rs` (Postgres real, sem Redis/Protheus).
- **Docs**: `AGENTS.md` (raiz/`crates/api`/`crates/web-leptos`), `backlog.md` e `seed/ideas.json` (status da ideia #11 ao concluir).
- **Fora de escopo**: EDI fixed-width, upload para object storage, fila externa (Kafka/RabbitMQ), retry/cancelamento manual de jobs, agendamento, exportação e integração real com Protheus.
