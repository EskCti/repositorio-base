# pdf Specification

## Purpose
Gerar relatórios PDF sob demanda em streaming com baixo consumo de memória, a partir de conteúdo customizado ou dos dados do portfólio, expondo API autenticada, observabilidade e download no web admin.

## Requirements

### Requirement: Geração autenticada de PDF em streaming
O sistema SHALL exigir Bearer JWT válido em `GET /api/pdf/reports/portfolio` e `POST /api/pdf/reports/custom`, permitindo qualquer papel autenticado (`admin` ou `member`) e retornando 401 com `{ "errors": [...] }` quando o token estiver ausente ou inválido. Em sucesso, a resposta MUST ser `200 OK` com `Content-Type: application/pdf`, `Content-Disposition: attachment; filename="<nome>.pdf"`, `Cache-Control: no-store` e `X-Content-Type-Options: nosniff`, enviada em streaming (sem `Content-Length`) com corpo iniciando em `%PDF-1.4` e terminando em `%%EOF`. Erros de validação MUST retornar 400 com a lista completa de erros em `{ "errors": [...] }` (RN-008).

#### Scenario: Usuário autenticado baixa o relatório do portfólio
- **WHEN** um usuário autenticado chama `GET /api/pdf/reports/portfolio`
- **THEN** a API responde 200 com `application/pdf`, `Content-Disposition` de anexo `.pdf`, headers de cache/segurança e um PDF válido em streaming

#### Scenario: Usuário autenticado gera relatório customizado
- **WHEN** um usuário autenticado envia `POST /api/pdf/reports/custom` com um relatório válido
- **THEN** a API responde 200 com um PDF válido contendo as seções, parágrafos e tabelas enviados

#### Scenario: Requisição sem token
- **WHEN** qualquer endpoint de PDF é chamado sem `Authorization` ou com token inválido
- **THEN** a API responde 401 com `{ "errors": [...] }`

### Requirement: Relatório do portfólio
O sistema SHALL montar o relatório do portfólio com um resumo de saúde (total de projetos e totais por status) e uma tabela de projetos contendo nome, status, data de início, data de término e quantidades de equipes e tecnologias vinculadas, usando os dados de leitura do Catalog. O endpoint MUST aceitar o filtro opcional `status` (`Planned`, `InProgress`, `Completed`, `Cancelled`, `Archived`, case-insensitive) que MUST filtrar a tabela de projetos; status inválido MUST retornar 400 com `{ "errors": [...] }`. Quando não houver projetos, o relatório MUST ser gerado mesmo assim, indicando ausência de projetos.

#### Scenario: Relatório completo do portfólio
- **WHEN** existem projetos cadastrados e o usuário chama `GET /api/pdf/reports/portfolio`
- **THEN** o PDF contém o resumo de saúde e a tabela com todos os projetos ordenados por nome

#### Scenario: Filtro por status
- **WHEN** o usuário chama `GET /api/pdf/reports/portfolio?status=Completed`
- **THEN** a tabela do PDF contém apenas projetos `Completed`, preservando o resumo de saúde geral

#### Scenario: Status inválido
- **WHEN** o usuário chama `GET /api/pdf/reports/portfolio?status=unknown`
- **THEN** a API responde 400 com `{ "errors": [...] }`

#### Scenario: Portfólio sem projetos
- **WHEN** não há projetos cadastrados e o usuário gera o relatório do portfólio
- **THEN** a API responde 200 com um PDF válido indicando que não há projetos

### Requirement: Relatório customizado e validação acumulada
O sistema SHALL aceitar em `POST /api/pdf/reports/custom` um JSON com `title` (obrigatório, 2..=120 caracteres após trim), `subtitle` (opcional, ≤200 caracteres), e `sections` (1 a `PDF_MAX_SECTIONS`) onde cada seção MUST ter `heading` (1..=120 caracteres), `paragraphs` (cada um com 1..=2000 caracteres) e/ou `table` opcional com `headers` (1..=6 cabeçalhos de 1..=60 caracteres) e `rows` (cada linha MUST ter exatamente a quantidade de células dos cabeçalhos, cada célula ≤200 caracteres). Cada seção MUST conter ao menos um parágrafo ou tabela. O total de linhas de tabela no relatório MUST ser ≤ `PDF_MAX_ROWS`. Todas as violações MUST ser acumuladas e retornadas juntas em 400 com `{ "errors": [...] }`; JSON malformado MUST retornar 400 no mesmo envelope.

#### Scenario: Relatório customizado válido
- **WHEN** o usuário envia título, subtítulo, seções com parágrafos e uma tabela válida
- **THEN** a API responde 200 com o PDF contendo todo o conteúdo na ordem enviada

#### Scenario: Múltiplos erros de validação
- **WHEN** o usuário envia título vazio, seção sem heading e linha com quantidade de células diferente dos cabeçalhos
- **THEN** a API responde 400 com todos os erros na lista `errors`

#### Scenario: Limites excedidos
- **WHEN** o relatório excede `PDF_MAX_SECTIONS` seções ou `PDF_MAX_ROWS` linhas de tabela
- **THEN** a API responde 400 com erro indicando o limite excedido

#### Scenario: JSON inválido
- **WHEN** o corpo não é um JSON válido para o contrato
- **THEN** a API responde 400 com `{ "errors": [...] }`

### Requirement: Layout, paginação e estrutura PDF determinísticos
O sistema SHALL renderizar o PDF em A4 retrato com fontes Helvetica/Helvetica-Bold embutidas no padrão PDF (sem arquivo de fonte externo), margens fixas, cabeçalho com o título do relatório e rodapé com o título e o número da página corrente. Parágrafos e células de tabela MUST sofrer quebra de linha por palavra respeitando a largura disponível, linhas são quebradas automaticamente quando não cabem na página e o cabeçalho da tabela MUST ser repetido em cada nova página. Texto MUST ser codificado em WinAnsi/Latin-1 com escape de `(`, `)` e `\`, preservando acentos do português. A estrutura PDF MUST ser válida (objetos, `/Pages`, `/Page`, `/Font`, streams de conteúdo, tabela `xref` com offsets corretos, `trailer` com `/Root` e `/Size`, `startxref` e `%%EOF`) e a mesma entrada com os mesmos metadados MUST produzir bytes idênticos.

#### Scenario: Determinismo
- **WHEN** o mesmo relatório é gerado duas vezes com o mesmo `generated_by` e `generated_at`
- **THEN** os dois PDFs são byte a byte idênticos

#### Scenario: Quebra de página e rodapé
- **WHEN** o relatório possui conteúdo maior que uma página A4
- **THEN** o PDF contém múltiplas páginas, cada uma com cabeçalho/rodapé e número de página sequencial

#### Scenario: Estrutura e offsets válidos
- **WHEN** o PDF gerado é inspecionado
- **THEN** cada offset da `xref` aponta para o início de um objeto `N 0 obj`, `startxref` aponta para `xref` e o trailer referencia o catálogo raiz

#### Scenario: Caracteres especiais e acentos
- **WHEN** o conteúdo contém parênteses, barra invertida e acentos (ex.: `Relatório (ação)`)
- **THEN** o PDF é gerado sem erro e o texto é preservado na codificação WinAnsi

### Requirement: Baixo consumo de memória e streaming
O sistema SHALL gerar e transmitir o PDF sem materializar o documento completo em memória: o writer MUST emitir os objetos página a página, mantendo apenas o estado da página corrente e a tabela de offsets dos objetos, e a resposta HTTP MUST entregar os bytes em chunks de no máximo `PDF_CHUNK_BYTES` bytes. O tamanho de cada chunk emitido MUST ser ≤ `PDF_CHUNK_BYTES` e o header `Content-Length` MUST NOT ser definido. O sistema MUST respeitar `PDF_MAX_SECTIONS` (default 50), `PDF_MAX_ROWS` (default 1000) e `PDF_CHUNK_BYTES` (default 8192), configuraíveis por ambiente; valores inválidos ou não positivos MUST impedir a inicialização da configuração.

#### Scenario: Resposta em chunks
- **WHEN** um relatório grande é solicitado via API
- **THEN** a resposta não possui `Content-Length` e o corpo é entregue em múltiplos chunks, cada um com tamanho ≤ `PDF_CHUNK_BYTES`

#### Scenario: Configuração por ambiente
- **WHEN** `PDF_CHUNK_BYTES=4096`, `PDF_MAX_SECTIONS=10` e `PDF_MAX_ROWS=100` são definidos
- **THEN** os limites e o tamanho de chunk passam a valer para a geração

#### Scenario: Configuração inválida
- **WHEN** `PDF_CHUNK_BYTES=0` ou um valor não numérico é definido
- **THEN** o carregamento da configuração falha com erro explícito

### Requirement: Documentação e observabilidade de PDF
Os endpoints de PDF SHALL aparecer no contrato OpenAPI consolidado em `/api-docs/openapi.json`/`/docs` com segurança Bearer e resposta `application/pdf`, e MUST ser observados pela telemetria transversal. O sistema MUST expor em `/metrics` os contadores Prometheus `pdf_documents_generated_total` com rótulos `template` (`portfolio`/`custom`) e `status` (`completed`/`failed`) e `pdf_bytes_generated_total` com rótulo `template`. Gerações concluídas MUST incrementar `completed` e os bytes correspondentes; falhas de validação de um usuário autenticado, de fonte de dados ou durante a transmissão MUST incrementar `failed`. O sistema MUST emitir span de tracing `pdf_generate` com `template`, `status`, `pages` e `bytes`.

#### Scenario: Documentação inclui os endpoints
- **WHEN** o documento OpenAPI é consultado
- **THEN** ele contém `/api/pdf/reports/portfolio` e `/api/pdf/reports/custom` com `bearer_auth` e resposta `application/pdf`

#### Scenario: Contadores após geração
- **WHEN** um relatório de portfólio e um customizado são gerados com sucesso e `GET /metrics` é consultado
- **THEN** `pdf_documents_generated_total{template="portfolio",status="completed"}` e `pdf_documents_generated_total{template="custom",status="completed"}` valem ao menos 1 e `pdf_bytes_generated_total` é maior que zero para ambos os templates

### Requirement: Superfície web admin de PDF
O web admin SHALL oferecer a rota protegida `/pdf` com sessão autenticada para: (a) gerar e baixar o relatório do portfólio com filtro opcional de status; (b) montar um relatório customizado com título, subtítulo e seções (heading, parágrafos e tabela opcional, com adicionar/remover seções) e baixá-lo no browser. A página MUST exibir a lista completa de erros retornada pela API (RN-008) e o shell admin MUST incluir o item "PDF" na navegação.

#### Scenario: Download do relatório do portfólio pela web
- **WHEN** um usuário autenticado abre `/pdf` e solicita o relatório do portfólio (opcionalmente com status)
- **THEN** o browser inicia o download de um arquivo `.pdf` válido gerado pela API

#### Scenario: Relatório customizado pela web
- **WHEN** o usuário preenche título, seções e tabela e clica em gerar
- **THEN** o browser inicia o download do PDF customizado correspondente

#### Scenario: Erro de negócio na web
- **WHEN** a API rejeita o relatório (ex.: 400 de validação ou 401 de sessão expirada)
- **THEN** a página exibe todas as mensagens de erro retornadas
