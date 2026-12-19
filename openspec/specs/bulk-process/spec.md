# bulk-process Specification

## Purpose

Ingerir arquivos CSV e XML de pedidos em lote de forma autenticada, assíncrona e idempotente, validando cada linha, persistindo os registros válidos e expondo o progresso e o relatório completo de erros para operadores e para a vitrine técnica.

## Requirements

### Requirement: Upload autenticado e idempotente de arquivos de pedidos
O sistema SHALL aceitar `POST /api/bulk/jobs` como `multipart/form-data` com um arquivo CSV ou XML de pedidos, exigindo Bearer JWT válido. Requisições sem token MUST retornar 401 com `{ "errors": [...] }`. O upload MUST ser limitado por `BULK_MAX_FILE_BYTES`; arquivos acima do limite MUST retornar 413 com `{ "errors": [...] }` e arquivos vazios, com extensão/formato não suportado ou conteúdo inválido MUST retornar 400 com `{ "errors": [...] }`. O sistema MUST calcular o SHA-256 do conteúdo e garantir idempotência por uploader: reenvio do mesmo conteúdo MUST retornar o job já existente com `deduplicated: true` sem criar novo processamento. Um upload novo MUST retornar 202 com o job criado em status `Pending`.

#### Scenario: Upload de CSV válido
- **WHEN** um usuário autenticado envia um CSV de pedidos com cabeçalho válido e dentro dos limites
- **THEN** a API responde 202 com o job (`id`, `status = "Pending"`, `format = "csv"`, `deduplicated = false`) e inicia o processamento assíncrono

#### Scenario: Upload sem token
- **WHEN** `POST /api/bulk/jobs` é chamado sem `Authorization`
- **THEN** a API responde 401 com a lista de erros e nenhum job é criado

#### Scenario: Reenvio idêntico (idempotência)
- **WHEN** o mesmo usuário reenvia um arquivo com conteúdo idêntico a um job anterior
- **THEN** a API responde 200 com o job existente e `deduplicated = true`, sem criar outro job

#### Scenario: Arquivo acima do limite
- **WHEN** o arquivo excede `BULK_MAX_FILE_BYTES`
- **THEN** a API responde 413 com `{ "errors": [...] }` e nenhum job é criado

#### Scenario: Formato não suportado
- **WHEN** o arquivo enviado não é CSV nem XML reconhecível
- **THEN** a API responde 400 com `{ "errors": [...] }` e nenhum job é criado

### Requirement: Processamento assíncrono com ciclo de vida e progresso
O sistema SHALL processar o lote fora do ciclo de request, com estados `Pending`, `Processing`, `Completed`, `CompletedWithErrors` e `Failed`. O progresso MUST ser persistido e consultável (`total_rows`, `processed_rows`, `success_rows`, `error_rows`), junto com `created_at`, `started_at` e `finished_at`. Jobs sem nenhuma linha inválida MUST terminar em `Completed`; jobs com ao menos uma linha inválida e ao menos uma válida MUST terminar em `CompletedWithErrors`; falhas de infraestrutura ou limite de linhas excedido MUST terminar em `Failed` com motivo legível. Jobs interrompidos por reinício do processo MUST ser retomados ou finalizados com motivo, nunca permanecer indefinidamente em `Processing`.

#### Scenario: Job concluído sem erros
- **WHEN** um job com todas as linhas válidas é processado
- **THEN** o status passa a `Completed` com `processed_rows = success_rows` e `error_rows = 0`

#### Scenario: Job concluído com erros
- **WHEN** um job contém linhas válidas e inválidas
- **THEN** o status passa a `CompletedWithErrors` com contadores coerentes e os erros disponíveis no relatório

#### Scenario: Falha de processamento
- **WHEN** ocorre falha de infraestrutura durante o processamento
- **THEN** o status passa a `Failed` com motivo legível e o job não é reprocessado automaticamente

#### Scenario: Limite de linhas excedido
- **WHEN** o arquivo contém mais linhas do que `BULK_MAX_ROWS`
- **THEN** o job termina em `Failed` com motivo indicando o limite excedido

### Requirement: Contratos de entrada CSV e XML e validação por linha
O sistema SHALL interpretar CSV com cabeçalho `numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario` (uma linha por item, agrupadas por `numero+filial`; delimitador `,` ou `;` detectado no cabeçalho) e XML no formato `<pedidos><pedido numero="..." filial="..." cliente="..." loja="..." data_emissao="..." status="..."><itens><item produto="..." descricao="..." quantidade="..." preco_unitario="..."/></itens></pedido></pedidos>`. Cada linha MUST ser validada com acúmulo de **todos** os erros encontrados (RN-008): campos obrigatórios não vazios, `data_emissao` em ISO `YYYY-MM-DD`, `quantidade` maior que zero, `preco_unitario` maior ou igual a zero, limites de tamanho por campo e ausência de duplicidade de `numero+filial` no mesmo arquivo. Linhas inválidas MUST gerar erros com `row_number`, `field` (quando aplicável) e `message`, e MUST NOT ser persistidas. Pedidos válidos MUST ser persistidos com seus itens e `total_value` calculado pela soma de `quantidade × preco_unitario`. O relatório MUST ser paginado e preservar todos os erros de todas as linhas.

#### Scenario: Linha com múltiplos erros
- **WHEN** uma linha tem data inválida, quantidade zero e campo obrigatório vazio
- **THEN** o relatório contém os três erros para o mesmo `row_number`, com os campos identificados

#### Scenario: Pedido válido persistido
- **WHEN** um pedido com itens válidos é processado
- **THEN** o pedido e seus itens ficam persistidos com `total_value` calculado e contam em `success_rows`

#### Scenario: Pedido duplicado no arquivo
- **WHEN** o mesmo `numero+filial` aparece em mais de uma linha do arquivo
- **THEN** as ocorrências excedentes são reportadas como erro e não são persistidas

#### Scenario: Relatório paginado
- **WHEN** o job possui mais erros do que o `per_page` solicitado
- **THEN** `GET /api/bulk/jobs/{id}/errors` retorna a página solicitada com `page`, `per_page` e `total`

### Requirement: Consulta de jobs e isolamento de acesso
O sistema SHALL expor `GET /api/bulk/jobs` (paginado, com filtro opcional por `status`) e `GET /api/bulk/jobs/{id}` protegidos por Bearer JWT, retornando `id`, `file_name`, `format`, `file_size_bytes`, `uploaded_by`, `status`, contadores, timestamps e `failure_reason` quando houver. Jobs inexistentes MUST retornar 404 com `{ "errors": [...] }`. Requisições sem token MUST retornar 401.

#### Scenario: Listagem paginada
- **WHEN** um usuário autenticado consulta `GET /api/bulk/jobs?page=1&per_page=20`
- **THEN** a API responde 200 com `items`, `page`, `per_page` e `total`

#### Scenario: Filtro por status
- **WHEN** o usuário consulta `GET /api/bulk/jobs?status=CompletedWithErrors`
- **THEN** apenas jobs nesse status são retornados

#### Scenario: Job inexistente
- **WHEN** o usuário consulta `GET /api/bulk/jobs/{id}` com um `id` desconhecido
- **THEN** a API responde 404 com `{ "errors": [...] }`

### Requirement: Documentação e observabilidade do processamento em lote
Os endpoints do módulo SHALL aparecer no contrato OpenAPI consolidado em `/api-docs/openapi.json`/`/docs` com segurança Bearer e MUST ser observados pela telemetria transversal. O sistema MUST expor contadores Prometheus `bulk_jobs_total` (por status final) e `bulk_rows_processed_total` (por resultado `success`/`error`) em `/metrics`, além de spans de tracing com o `job_id` durante o processamento.

#### Scenario: Documentação inclui o módulo
- **WHEN** o documento OpenAPI é consultado
- **THEN** ele contém `/api/bulk/jobs`, `/api/bulk/jobs/{id}` e `/api/bulk/jobs/{id}/errors` com `bearer_auth`

#### Scenario: Métricas do lote
- **WHEN** um job termina e `GET /metrics` é consultado
- **THEN** `bulk_jobs_total` e `bulk_rows_processed_total` refletem o job e suas linhas

### Requirement: Superfície web admin de processamento em lote
O web admin SHALL oferecer `/bulk` para upload de arquivo e listagem paginada de jobs (status, progresso e data) e `/bulk/{id}` para detalhe do job com progresso atualizado automaticamente enquanto `Pending`/`Processing` e tabela paginada de erros. As rotas MUST exigir sessão autenticada, exibindo a lista completa de erros retornada pela API (RN-008).

#### Scenario: Upload pela web
- **WHEN** um usuário autenticado seleciona um arquivo CSV/XML em `/bulk` e envia
- **THEN** a página informa o job criado e ele aparece na listagem

#### Scenario: Acompanhamento do job
- **WHEN** o usuário abre `/bulk/{id}` de um job em andamento
- **THEN** a página atualiza o progresso até o status final e exibe os erros por linha quando houver
