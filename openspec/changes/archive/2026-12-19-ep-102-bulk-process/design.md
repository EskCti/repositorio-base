## Context

Ver `proposal.md` — Why. O monólito modular já tem Identity (`AuthUser`, JWT HS256 `sub/role/exp`), agregador OpenAPI `/docs`, telemetria global (`/metrics` com registry manual + `TraceLayer`/OTel), migrations embutidas (`sqlx::migrate!` no boot) e padrão de módulo por BC (`domain/application/infrastructure/interfaces/http`) usado por Identity/Catalog/Showcase/Gateway. O `AppState` atual carrega `db: PgPool`, `auth: AuthConfig` e `gateway: GatewayRuntime`. Não há upload multipart, parse de arquivos nem processamento assíncrono no workspace. O Postgres é o único estado externo compartilhado; Redis existe para o Gateway e não é requerido aqui (DEC-001/DEC-017: sem broker no R1).

## Goals / Non-Goals

**Goals:**
- Módulo `bulk` empacotado em `crates/api/src/modules/bulk` com domínio puro (sem Axum/sqlx/reqwest) e testes ≥95% em domain+application.
- Pipeline determinístico: upload → validação → job persistido → processamento assíncrono in-process → relatório de erros.
- Parsers streaming (CSV e XML) com acúmulo completo de erros por linha (RN-008) e persistência em lote.
- Idempotência por uploader + SHA-256 e recuperação de jobs após restart.
- Superfície web Leptos completa (`/bulk`, `/bulk/{id}`) pelo padrão de server fns.
- E2E determinístico com Postgres real e sem Redis/Protheus, usando modo síncrono de processamento.

**Non-Goals:**
- EDI fixed-width, upload para object storage (S3/MinIO) ou arquivos grandes (>10 MB).
- Fila externa (Kafka/RabbitMQ), retry manual, cancelamento ou agendamento de jobs.
- Integração com Protheus real, exportação de resultados ou download do arquivo original.
- Autorização diferenciada por papel: qualquer usuário autenticado pode enviar e consultar jobs.

## Decisions

- **Módulo dentro de `crates/api` (`modules/bulk`)**: reutiliza `AuthUser`, `ApiError`, `AppState`, `openapi` e `telemetry`; um crate/serviço separado duplicaria JWT/telemetria e exigiria novo processo no compose. Alternativa descartada: crate `bulk` isolado.
- **Camadas**:
  - `domain`: VOs (`JobId`, `FileName`, `FileFormat` [Csv|Xml], `FileHash`, `RowNumber`, `OrderNumber`, `Branch`, `CustomerCode`, `StoreCode`, `IssueDate`, `OrderStatus`, `ProductCode`, `Description`, `Quantity`, `Money`), entidades/aggregates (`BulkJob` com transições `start/finish/fail/record_progress`, `BulkOrder`, `BulkOrderItem`, `BulkRowError`), portas (`BulkJobRepository`, `BulkOrderRepository`, `BulkRowErrorRepository`, `OrderFileParser`), erros de domínio via `DomainErrors`.
  - `application`: `CreateBulkJobUseCase` (valida multipart, extensão/content-type + sniff, hash, idempotência), `GetBulkJobUseCase`, `ListBulkJobsUseCase`, `ListBulkJobErrorsUseCase`, `ProcessBulkJobUseCase` (parse streaming → validação → inserts em lote → progresso/status), DTOs de entrada/saída e paginação.
  - `infrastructure`: `CsvOrderParser` (`csv` crate, `flexible(true)` e detecção de delimitador `,`/`;` pela contagem no cabeçalho), `XmlOrderParser` (`quick-xml` em modo streaming, rejeita `<!DOCTYPE>`/entidades), `SqlxBulkJobRepository`, `SqlxBulkOrderRepository`, `SqlxBulkRowErrorRepository`, `TokioBulkJobRunner`.
  - `interfaces/http`: handlers `POST /api/bulk/jobs` (multipart), `GET /api/bulk/jobs`, `GET /api/bulk/jobs/{id}`, `GET /api/bulk/jobs/{id}/errors`, rotas e anotações `utoipa`.
- **Contratos de arquivo** (entrada):
  - CSV: cabeçalho obrigatório `numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario` (case-insensitive, trim); uma linha por item; linhas com mesmo `(numero, filial)` são agrupadas em um `BulkOrder`; `total_value = Σ quantidade × preco_unitario`.
  - XML: raiz `<pedidos>`, cada `<pedido numero="..." filial="..." cliente="..." loja="..." data_emissao="..." status="...">` com `<itens><item produto="..." descricao="..." quantidade="..." preco_unitario="..."/></itens></pedidos>` (atributos; trim aplicado). Pedido sem itens → erro na linha do pedido.
  - `row_number` é 1-based: no CSV é a linha física do arquivo (cabeçalho = linha 1); no XML é o índice do `<pedido>` (1-based).
  - Validação acumulativa por linha: obrigatórios e limites (`numero` 1..=30, `filial` 1..=10, `cliente` 1..=20, `loja` 1..=10, `data_emissao` ISO `YYYY-MM-DD`, `status` 1..=30, `produto` 1..=30, `descricao` 1..=200), `quantidade > 0`, `preco_unitario >= 0`, `(numero, filial)` duplicado no arquivo. Decimais via `rust_decimal` (sem `f64`); quantidade `NUMERIC(18,4)`, valores `NUMERIC(18,2)`.
- **Upload e idempotência**:
  - `axum` com feature `multipart`; campo `file` obrigatório; demais campos ignorados. Limite `BULK_MAX_FILE_BYTES` (default 10_485_760) aplicado pelo `DefaultBodyLimit` da rota um pouco acima + checagem exata do tamanho lido, respondendo 413 no envelope `{ "errors": [...] }` via nova variante `ApiError::PayloadTooLarge`. Conteúdo precisa ser UTF-8 válido (senão 400).
  - Formato detectado pela extensão (`.csv`/`.xml`) com fallback de sniff do primeiro caractere não-branco (`<` → XML; caso contrário CSV); extensão divergente do conteúdo ou não suportada → 400.
  - SHA-256 (`sha2`) do conteúdo bruto; índice único `(uploaded_by, file_sha256)` garante idempotência. Fluxo: `INSERT ... ON CONFLICT (uploaded_by, file_sha256) DO NOTHING RETURNING id`; se nada voltou, busca o existente e responde 200 com `deduplicated: true`; se inseriu, responde 202 com `deduplicated: false` e dispara o runner.
- **Persistência (migration `0007_bulk_jobs.sql`, schema próprio do módulo)**:
  - `bulk_jobs` (`id uuid pk`, `uploaded_by uuid not null` sem FK cross-BC, `file_name text`, `format text check in ('csv','xml')`, `file_sha256 text`, `file_size_bytes bigint`, `content bytea`, `status text`, `total_rows bigint default 0`, `processed_rows bigint default 0`, `success_rows bigint default 0`, `error_rows bigint default 0`, `failure_reason text`, `created_at timestamptz`, `started_at timestamptz`, `finished_at timestamptz`; unique `(uploaded_by, file_sha256)`; index `(status, created_at desc)`).
  - `bulk_orders` (`id uuid pk`, `job_id uuid references bulk_jobs on delete cascade`, `order_number`, `branch`, `customer_code`, `store_code`, `issue_date date`, `order_status`, `total_value numeric(18,2)`, `created_at`; unique `(job_id, order_number, branch)`).
  - `bulk_order_items` (`id uuid pk`, `order_id uuid references bulk_orders on delete cascade`, `product_code`, `description`, `quantity numeric(18,4)`, `unit_price numeric(18,2)`).
  - `bulk_row_errors` (`id bigserial pk`, `job_id uuid references bulk_jobs on delete cascade`, `row_number bigint`, `field text`, `message text`, `created_at`; index `(job_id, row_number, id)`).
  - Raw `content` fica no job para permitir retomada após restart; é descartado (set NULL) ao finalizar (`Completed*`/`Failed`) para não inflar o banco.
- **Processamento assíncrono**:
  - `TokioBulkJobRunner` compartilhado no `AppState` (`BulkRuntime { settings, runner }`), com `tokio::sync::Semaphore` limitando `BULK_WORKER_CONCURRENCY` (default 2); `enqueue(job_id)` faz `tokio::spawn` de `ProcessBulkJobUseCase`.
  - `ProcessBulkJobUseCase`: carrega job+content, marca `Processing` (`started_at`), faz parse streaming agrupando pedidos; para cada linha/pedido com erro grava em `bulk_row_errors` (em batches) e conta `error_rows`; pedidos válidos são inseridos em lote (chunks de 500) com itens em transação; atualiza contadores periodicamente (a cada chunk) e ao final define `Completed` (0 erros), `CompletedWithErrors` (≥1 erro e ≥1 sucesso) ou `Failed` (0 sucessos com erros? Não: erro de arquivo estrutural/limite → `Failed`; linhas inválidas com 0 válidos → `CompletedWithErrors` se o parse foi concluído) e limpa `content`. Exceções de parse irrecuperáveis (XML malformado, CSV sem cabeçalho) ou `BULK_MAX_ROWS` excedido → `Failed` com `failure_reason`.
  - `BULK_SYNC_PROCESSING=true` executa o processamento inline antes de responder (usado nos E2E; default `false` em produção).
  - Boot: `recover_interrupted` seleciona jobs `Pending`/`Processing`, marca `Processing` como `Pending` (limpa `started_at`) e reenfileira todos; como o `content` está no banco, o trabalho é refeito de forma idempotente (tabelas filhas do job são limpas antes de reprocessar).
- **API e erros**:
  - `ApiError` ganha `PayloadTooLarge(Vec<String>)` (413) mantendo o envelope `{ "errors": [...] }`; 400/401/404/413/500 reutilizam variantes existentes.
  - DTOs: `BulkJobOutDTO { id, file_name, format, file_size_bytes, uploaded_by, status, total_rows, processed_rows, success_rows, error_rows, failure_reason, created_at, started_at, finished_at }`; `BulkJobCreatedOutDTO { job, deduplicated }`; `BulkJobPageOutDTO { items, page, per_page, total }`; `BulkRowErrorOutDTO { row_number, field, message }` + página.
  - Paginação `page` (default 1, ≥1) e `per_page` (default 20, 1..=100); `status` inválido → 400 com lista.
  - Listagem expõe todos os jobs (painel interno compartilhado), ordenados por `created_at desc`.
- **Métricas e tracing**: estender `telemetry::metrics` com um mapa de contadores nomeados (`bulk_jobs_total{status}` e `bulk_rows_processed_total{result}`) renderizado junto ao bloco HTTP; `ProcessBulkJobUseCase` emite `tracing::info_span!("bulk_job", job_id)` e eventos de início/fim/falha. Rotas do módulo herdam o middleware HTTP.
- **OpenAPI**: registrar handlers/DTOs em `crates/api/src/openapi` com `security(("bearer_auth" = []))`; o corpo multipart é documentado como `request_body(content = "multipart/form-data", content_type = "multipart/form-data")` com schema do arquivo.
- **Config**: `BulkSettings { max_file_bytes: usize, max_rows: usize, worker_concurrency: usize, sync_processing: bool }` em `config.rs` (`BULK_MAX_FILE_BYTES` default 10 MiB, `BULK_MAX_ROWS` default 100_000, `BULK_WORKER_CONCURRENCY` default 2, `BULK_SYNC_PROCESSING` default false), com parsing validado (inteiros > 0). `AppState` ganha `bulk: BulkRuntime`; construtores de teste/E2E atualizados.
- **Web (Leptos)**: nova feature `features/bulk` com `domain` (`BulkJob`, `BulkRowError`, `BulkPage`, `BulkJobForm`/status), `application` (`IBulkApi` + use cases `CreateBulkJobUseCase`, `ListBulkJobsUseCase`, `GetBulkJobUseCase`, `ListBulkJobErrorsUseCase`), `infrastructure` (`HttpBulkApi` com `#[server]` chamando a API via `reqwest` server-side com `bearer_auth(token)`; upload envia `multipart` com o texto recebido), `presentation` (páginas `/bulk` e `/bulk/{id}` seguindo o padrão de Showcase: formulário com `<input type="file">`, leitura via `FileReader` em `cfg(target_arch = "wasm32")`, lista de erros completa, polling com `set_interval` while `Pending`/`Processing`). Rotas protegidas por `RequireAuth` em `app.rs`, item "Processamento em Lote" em `shell_navigation`.
- **Testes**:
  - Unitários: VOs/aggregates, parsers CSV/XML (válido, delimitador `;`, múltiplos erros na linha, duplicado, XML malformado, DTD rejeitado, limite de linhas), use cases com fakes/in-memory DB, métricas.
  - E2E `crates/api/tests/bulk_e2e.rs` (requer `DATABASE_URL`, senão skip): migra, cria usuários via Identity/repositórios, emite JWT HS256, monta router com `BulkSettings { sync_processing: true, .. }`; cobre 401, 202 upload CSV, dedup 200, XML, `CompletedWithErrors` + erros paginados, 400 formato inválido, 413 acima do limite, listagem/filtro, 404, paths em `/docs` e contadores em `/metrics`.
  - Web: testes unitários de modelos/use cases e `cargo leptos build` (SSR+hydrate) no fechamento.

## Risks / Trade-offs

- **Arquivo inteiro em memória (multipart → `Vec<u8>` → `bytea`)** → limite rígido de 10 MiB por arquivo e de 100k linhas; streaming fica no parse (não no upload). Evolução: object storage/chunked upload em release futura.
- **Task in-process perdida em restart/deploy** → recuperação no boot reenfileira `Pending`/`Processing` a partir do `content` persistido; processamento limpa filhas antes de refazer (idempotente).
- **Concorrência de uploads idênticos (corrida no índice único)** → `ON CONFLICT DO NOTHING RETURNING` + fallback de busca do existente; nunca duplica job.
- **XML malicioso (XXE/billion laughs)** → `quick-xml` não expande entidades externas e o parser rejeita `<!DOCTYPE>`/`<!ENTITY>`; limite de linhas e tamanho complementam.
- **Precisão monetária** → `rust_decimal` no domínio e `NUMERIC` no banco, evitando `f64`.
- **E2E dependente de background task** → `BULK_SYNC_PROCESSING` injetado nos testes elimina flakiness; o caminho assíncrono é coberto por teste unitário do runner (sem Postgres com fake repo).
- **Polling web gera requisições repetidas** → intervalo de 2s e parada automática ao atingir status terminal; sem WebSocket/SSE no R1.
- **Upload via server fn trafega texto** → formatos suportados são texto UTF-8; limite de 10 MiB tornado explícito na UI; binário é rejeitado com erro claro.
