# ml-pricing Specification

## Purpose

Oferecer o precificador/auditor Mercado Livre do Portfolio Hub: gestão autenticada de ofertas/anúncios, cálculo determinístico de "você recebe", lucro, margem e preço sugerido, relatório de divergências e importação assistida de CSV, com dados fiscais sempre copiados da fonte, API documentada/observada e superfície web admin no shell.

## Requirements

### Requirement: Acesso autenticado compartilhado do precificador
O sistema SHALL exigir Bearer JWT válido em todos os endpoints do precificador, retornando 401 com `{ "errors": [...] }` quando o token estiver ausente ou inválido. Usuários autenticados com papel `admin` ou `member` MUST poder listar, consultar, criar, editar, excluir, simular, importar e ver divergências; nenhuma rota do precificador MUST ser pública. O MVP MUST ser compartilhado entre usuários autenticados, sem escopo por dono ou multi-tenant.

#### Scenario: Requisição sem token
- **WHEN** qualquer endpoint `/api/pricing/*` é chamado sem `Authorization`
- **THEN** a API responde 401 com `{ "errors": [...] }` e nenhuma oferta é alterada

#### Scenario: Token inválido
- **WHEN** um endpoint `/api/pricing/*` é chamado com token inválido ou expirado
- **THEN** a API responde 401 com `{ "errors": [...] }`

#### Scenario: Usuário member opera o precificador
- **WHEN** um usuário autenticado com papel `member` consulta, cria, edita, simula, importa ou exclui ofertas
- **THEN** a operação é permitida com os mesmos direitos do papel `admin`

### Requirement: Gestão de ofertas/anúncios
O sistema SHALL permitir listar, consultar, criar, editar e excluir ofertas via `GET/POST /api/pricing/offers`, `GET/PUT/DELETE /api/pricing/offers/{id}`. A criação MUST retornar 201 com a oferta persistida; consulta e edição MUST retornar 200; exclusão MUST retornar 204. O `code` (SKU/código) MUST ser normalizado com trim e maiúsculas, ter 1 a 64 caracteres e ser único; duplicidade MUST retornar 409 com `{ "errors": [...] }` sem alterar a oferta existente. Oferta inexistente MUST retornar 404 com `{ "errors": [...] }`. O `status` MUST ser `Active` ou `Inactive`, com default `Active` na criação.

#### Scenario: Criar oferta válida
- **WHEN** um usuário autenticado envia `POST /api/pricing/offers` com `code`, `title`, custo, tarifa, frete, preço atual, margem alvo e dados fiscais válidos
- **THEN** a API responde 201 com a oferta criada, `code` normalizado, status `Active` e os valores persistidos

#### Scenario: Código duplicado
- **WHEN** um usuário cria uma oferta com `code` já existente (após normalização)
- **THEN** a API responde 409 com `{ "errors": [...] }` e a oferta original permanece inalterada

#### Scenario: Consultar, editar e excluir oferta
- **WHEN** um usuário consulta, edita e depois exclui uma oferta existente
- **THEN** a consulta responde 200 com a oferta e o cálculo atualizado, a edição responde 200 com o novo estado e a exclusão responde 204; nova consulta ao mesmo identificador responde 404

#### Scenario: Oferta inexistente
- **WHEN** um usuário consulta, edita ou exclui um identificador desconhecido
- **THEN** a API responde 404 com `{ "errors": [...] }`

### Requirement: Validação determinística de oferta e dados fiscais
O sistema SHALL validar a oferta acumulando **todos** os erros de entrada e retornar 400 com `{ "errors": [...] }` quando houver qualquer violação. Valores monetários MUST ser interpretados em centavos inteiros de BRL e percentuais/tarifas/margens em basis points inteiros (10.000 = 100%), sem ponto flutuante nos cálculos financeiros. O `title` MUST ter 2 a 200 caracteres com trim; o custo do fornecedor MUST ser maior ou igual a zero; a tarifa percentual MUST estar entre 0 e 10.000 bps e a tarifa fixa MUST ser maior ou igual a zero; o frete MUST ser maior ou igual a zero; o preço atual MUST ser maior que zero; a margem alvo MUST estar entre 0 e 10.000 bps. Os dados fiscais `ncm`, `ean` e `csosn` MUST ser opcionais: `ncm` com 8 dígitos, `ean` com 8, 12, 13 ou 14 dígitos e `csosn` com 3 dígitos quando presentes. Campo fiscal vazio MUST ser tratado como ausente e MUST NOT receber valor padrão, derivado ou inventado.

#### Scenario: Múltiplos erros acumulados
- **WHEN** um usuário envia uma oferta com `ncm = "123"`, `ean = "123"` e `csosn = "12"`
- **THEN** a API responde 400 com os três erros fiscais na lista `errors` e nenhuma oferta é persistida

#### Scenario: Dados fiscais ausentes permanecem ausentes
- **WHEN** uma oferta é criada sem `ncm`, `ean` ou `csosn` (ou com campos vazios)
- **THEN** a oferta é aceita e os campos fiscais permanecem ausentes, sem qualquer valor preenchido automaticamente

#### Scenario: Limites numéricos inválidos
- **WHEN** um usuário envia preço atual zero ou negativo, margem alvo acima de 10.000 bps, tarifa percentual acima de 10.000 bps ou título vazio
- **THEN** a API responde 400 com todos os erros correspondentes na lista `errors`

#### Scenario: Custo zero permitido
- **WHEN** uma oferta é criada com custo do fornecedor igual a zero e demais campos válidos
- **THEN** a oferta é aceita, sem custo inventado, e o custo zero é sinalizado como divergência no cálculo/relatório

### Requirement: Cálculo de "você recebe", lucro, margem e preço sugerido
O sistema SHALL calcular, para cada oferta e em simulação, "você recebe" = preço atual − tarifa percentual − tarifa fixa − frete, lucro = "você recebe" − custo do fornecedor, margem atual = lucro ÷ preço atual em basis points e preço sugerido = (custo + frete + tarifa fixa) ÷ (1 − tarifa percentual − margem alvo). Os cálculos MUST usar aritmética inteira determinística com arredondamento half-up de centavos e basis points. Quando a tarifa percentual somada à margem alvo for maior ou igual a 100%, o preço sugerido MUST ser rejeitado como erro de domínio na lista `errors`, nunca resultando em `NaN` ou infinito. A simulação via `POST /api/pricing/simulate` MUST calcular sem persistir oferta.

#### Scenario: Cenário A sem tarifa e sem frete
- **WHEN** custo = 10000 centavos, tarifa percentual = 0, tarifa fixa = 0, frete = 0, preço atual = 12500 centavos e margem alvo = 2000 bps
- **THEN** o cálculo retorna "você recebe" = 12500, lucro = 2500, margem = 2000 bps e preço sugerido = 12500 centavos

#### Scenario: Cenário B com tarifa percentual e frete
- **WHEN** custo = 10000, tarifa percentual = 1200 bps, tarifa fixa = 0, frete = 2000, preço atual = 20000 e margem alvo = 2000 bps
- **THEN** o cálculo retorna "você recebe" = 15600, lucro = 5600, margem = 2800 bps e preço sugerido = 17647 centavos

#### Scenario: Cenário C com tarifa fixa
- **WHEN** custo = 5000, tarifa percentual = 0, tarifa fixa = 400, frete = 1000, preço atual = 7111 e margem alvo = 1000 bps
- **THEN** o cálculo retorna "você recebe" = 5711, lucro = 711, margem = 1000 bps e preço sugerido = 7111 centavos

#### Scenario: Cenário D com preço sugerido inviável
- **WHEN** custo = 10000, tarifa percentual = 6000 bps, frete = 0 e margem alvo = 4000 bps
- **THEN** a operação responde erro de validação/domínio com a lista de erros informando a inviabilidade, sem `NaN` e sem infinito

#### Scenario: Cenário E com prejuízo
- **WHEN** custo = 10000, tarifa percentual = 1000 bps, tarifa fixa = 0, frete = 2000, preço atual = 13000 e margem alvo = 2000 bps
- **THEN** o cálculo retorna "você recebe" = 9700, lucro = −300, margem = −231 bps, preço sugerido = 17143 centavos e divergência `Loss`

#### Scenario: Cenário F com margem abaixo do alvo
- **WHEN** custo = 10000, tarifa percentual = 1000 bps, tarifa fixa = 0, frete = 0, preço atual = 14000 e margem alvo = 2000 bps
- **THEN** o cálculo retorna "você recebe" = 12600, lucro = 2600, margem = 1857 bps, preço sugerido = 14286 centavos e divergência `MarginBelowTarget`

#### Scenario: Simulação não persiste
- **WHEN** um usuário chama `POST /api/pricing/simulate` com dados válidos
- **THEN** a API responde 200 com o cálculo, sem criar ou alterar ofertas no precificador

### Requirement: Relatório de divergências
O sistema SHALL classificar e listar divergências de anúncio em `GET /api/pricing/divergences`, com paginação e filtros opcionais por `severity` e `kind`, em ordenação estável. As divergências MUST seguir: lucro negativo → `Loss` com severidade `Critical`; margem atual abaixo da margem alvo com lucro não negativo → `MarginBelowTarget` com severidade `High` quando a diferença for maior ou igual a 500 bps e `Medium` quando menor que 500 bps; custo do fornecedor igual a zero → `MissingCost` com severidade `Medium`; ausência de algum dado fiscal → `MissingTaxData` com severidade `Low`; dado fiscal inválido em diagnóstico → `InvalidTaxData` com severidade `Low`. Oferta sem divergência MUST NOT aparecer no relatório.

#### Scenario: Divergência de prejuízo
- **WHEN** a oferta do cenário E é avaliada
- **THEN** o relatório contém `Loss` com severidade `Critical` para a oferta

#### Scenario: Margem abaixo do alvo com severidade por gap
- **WHEN** a oferta do cenário F tem gap de 143 bps e outra oferta tem gap maior ou igual a 500 bps
- **THEN** a primeira aparece como `MarginBelowTarget`/`Medium` e a segunda como `MarginBelowTarget`/`High`

#### Scenario: Cenário G com custo e dados fiscais ausentes
- **WHEN** uma oferta tem custo zero e sem `ncm`, `ean` e `csosn`
- **THEN** o relatório contém `MissingCost`/`Medium` e `MissingTaxData`/`Low` para a oferta

#### Scenario: Filtros e paginação
- **WHEN** o usuário consulta `GET /api/pricing/divergences?severity=Critical&kind=Loss&page=1&per_page=20`
- **THEN** a resposta contém apenas divergências que atendem aos filtros, com `items`, `page`, `per_page` e `total`; filtros inválidos retornam 400 com `{ "errors": [...] }`

#### Scenario: Sem divergências
- **WHEN** nenhuma oferta atende aos filtros ou não há divergências
- **THEN** a resposta é 200 com lista vazia e `total = 0`

### Requirement: Importação assistida CSV
O sistema SHALL aceitar importação em `POST /api/pricing/import` como `multipart/form-data` (campo `file`, `text/csv`) e retornar 200 com relatório `{ totalRows, acceptedRows, rejectedRows, errors[{ line, field, message }] }`. O CSV MUST ter cabeçalho canônico de 11 colunas: `code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn`; as 8 primeiras são obrigatórias e as 3 fiscais são opcionais. Cada linha MUST ser validada com acúmulo de erros por campo; linha inválida MUST NOT persistir parcialmente e MUST aparecer no relatório; linha válida MUST fazer upsert por `code` normalizado. Cabeçalho ausente/inválido ou arquivo vazio MUST retornar 400 com `{ "errors": [...] }`; arquivo acima de `PRICING_IMPORT_MAX_BYTES` MUST retornar 413; linhas acima de `PRICING_IMPORT_MAX_ROWS` MUST retornar 400. A importação MUST ser somente leitura, sem qualquer escrita/campanha/publicação no Mercado Livre.

#### Scenario: CSV de amostra com linhas válidas e inválidas
- **WHEN** o CSV de amostra contém SKU-001, SKU-002 e SKU-004 válidos e SKU-003 com `ncm = "123"`, `ean = "123"` e `csosn = "12"`
- **THEN** a API responde 200, aceita SKU-001, SKU-002 e SKU-004 (sem preencher dados fiscais ausentes) e rejeita SKU-003 com os três erros fiscais no relatório

#### Scenario: Linha inválida não persiste parcialmente
- **WHEN** uma linha do CSV tem um campo inválido
- **THEN** nenhum dado daquela linha é persistido e o relatório lista todos os erros da linha com `line`, `field` e `message`

#### Scenario: Upsert por código
- **WHEN** o CSV contém uma linha válida cujo `code` já existe
- **THEN** a oferta existente é atualizada pelo `code` e o relatório contabiliza a linha como aceita

#### Scenario: Cabeçalho inválido ou arquivo vazio
- **WHEN** o arquivo enviado não possui o cabeçalho canônico ou está vazio
- **THEN** a API responde 400 com `{ "errors": [...] }`

#### Scenario: Limites de arquivo e de linhas
- **WHEN** o arquivo excede `PRICING_IMPORT_MAX_BYTES` ou o CSV excede `PRICING_IMPORT_MAX_ROWS`
- **THEN** a API responde 413 no limite de bytes e 400 no limite de linhas, com `{ "errors": [...] }`

### Requirement: Contrato REST e formato de erro
O sistema SHALL expor os endpoints do precificador com status HTTP adequados (`201` criação, `200` leitura/edição/simulação/importação, `204` exclusão, `400` validação/consulta inválida, `401` sem autenticação, `404` oferta inexistente, `409` código duplicado, `413` arquivo acima do limite) e, em qualquer falha, corpo `{ "errors": [...] }` com a lista completa de erros (RN-008). Listagens MUST retornar `items`, `page`, `per_page` e `total`; paginação ou filtros inválidos MUST retornar 400.

#### Scenario: Listagem paginada e filtrada
- **WHEN** um usuário autenticado consulta `GET /api/pricing/offers?code=SKU&status=Active&page=1&per_page=20`
- **THEN** a API responde 200 com `items`, `page`, `per_page` e `total`, contendo as ofertas que atendem aos filtros com margem e preço sugerido calculados

#### Scenario: Filtro ou paginação inválidos
- **WHEN** a listagem é solicitada com `status=unknown`, `severity=unknown`, `kind=unknown`, `page=0` ou `per_page` fora do limite
- **THEN** a API responde 400 com `{ "errors": [...] }`

#### Scenario: Erros acumulados em envelope
- **WHEN** uma entrada viola mais de uma regra de validação
- **THEN** a API responde 400 com todas as mensagens em `errors`, nunca apenas a primeira

### Requirement: OpenAPI, observabilidade e configuração
Os endpoints do precificador SHALL aparecer no contrato OpenAPI consolidado em `/api-docs/openapi.json` e `/docs` com a tag `ml-pricing` e segurança Bearer, e MUST ser observados pela telemetria transversal. O sistema MUST expor em `/metrics` contadores Prometheus `pricing_*` (incluindo `pricing_offers_changes_total`, `pricing_divergences_detected_total` e `pricing_import_rows_total`) e MUST emitir spans de tracing `pricing_calculate` e `pricing_import` nas operações correspondentes. Os limites de importação MUST ser configuráveis por `PRICING_IMPORT_MAX_BYTES` e `PRICING_IMPORT_MAX_ROWS`.

#### Scenario: Documentação inclui o módulo
- **WHEN** o documento OpenAPI é consultado sem autenticação
- **THEN** ele contém `/api/pricing/offers`, `/api/pricing/offers/{id}`, `/api/pricing/simulate`, `/api/pricing/import` e `/api/pricing/divergences` com a tag `ml-pricing` e o esquema `bearer_auth`

#### Scenario: Contadores após operações
- **WHEN** ofertas são criadas/atualizadas/excluídas, cálculos são executados e uma importação é realizada, e depois `GET /metrics` é consultado
- **THEN** os contadores `pricing_*` refletem as operações realizadas

#### Scenario: Spans de cálculo e importação
- **WHEN** uma simulação/cálculo e uma importação são executadas dentro de uma requisição HTTP com `traceparent` válido
- **THEN** os spans `pricing_calculate` e `pricing_import` herdam o `trace_id` da requisição e registram erro quando a operação falha

### Requirement: Superfície web admin do precificador
O web admin SHALL oferecer rotas autenticadas `/pricing` (painel/lista de margens com filtros, paginação e estado vazio com CTAs), `/pricing/offers/new` (criação), `/pricing/offers/{id}` (detalhe/edição com cálculo, simulação e divergências), `/pricing/import` (upload/colagem CSV e relatório de erros) e `/pricing/divergences` (relatório com filtros por severidade/tipo). Todas as rotas MUST exigir sessão autenticada, MUST consumir a API via HTTP (nunca regra de negócio no cliente), MUST exibir a lista completa de erros retornada `{ "errors": [...] }` e MUST incluir o item "Precificador" no menu do shell admin. Os formulários MUST converter R$/percentual em centavos/bps na apresentação, manter campos fiscais opcionais sem default e atender aos critérios de acessibilidade WCAG 2.2 AA.

#### Scenario: Acesso anônimo redireciona para login
- **WHEN** um visitante sem sessão acessa qualquer rota `/pricing*`
- **THEN** a página não exibe dados do precificador e redireciona para `/login`

#### Scenario: Painel com estado vazio e com ofertas
- **WHEN** um usuário autenticado abre `/pricing` sem ofertas e depois com ofertas cadastradas
- **THEN** no estado vazio são exibidos os CTAs para importar e criar oferta; com ofertas, a tabela mostra código, título, preço atual, "você recebe", margem atual, margem alvo, preço sugerido, divergências e status, com filtros e paginação

#### Scenario: Criar, editar e simular pela web
- **WHEN** um usuário preenche `/pricing/offers/new`, salva e abre `/pricing/offers/{id}`
- **THEN** a oferta é criada via API, a página de detalhe exibe os cálculos ("você recebe", lucro, margem, preço sugerido) e divergências, e a edição/simulação atualiza os valores exibidos

#### Scenario: Importação pela web com relatório
- **WHEN** um usuário envia um CSV em `/pricing/import`
- **THEN** a página mostra o relatório com total, aceitas, rejeitadas e erros por linha/campo, sem ocultar a lista completa de erros e sem preencher dados fiscais ausentes

#### Scenario: Relatório de divergências e navegação
- **WHEN** um usuário abre `/pricing/divergences` e filtra por severidade/tipo
- **THEN** a página lista as divergências filtradas com link para `/pricing/offers/{id}` e o shell admin exibe o item "Precificador"

### Requirement: Limites do MVP (somente leitura e sem extensões)
O MVP MUST NOT oferecer escrita/ajuste automático de anúncio, campanhas, publicação nem integração real de escrita com o Mercado Livre; eventual integração futura MUST ser apenas de leitura. O MVP MUST NOT incluir impostos no cálculo, mobile, multi-tenant/owner, vínculo/join ao Catalog, exportação CSV/PDF ou múltiplos custos por faixa/quantidade.

#### Scenario: Nenhuma operação de escrita no Mercado Livre
- **WHEN** qualquer endpoint do precificador é chamado
- **THEN** não há chamada de escrita, publicação ou campanha ao Mercado Livre

#### Scenario: Dados fiscais nunca inventados
- **WHEN** uma oferta ou linha de importação não informa `ncm`, `ean` ou `csosn`
- **THEN** o sistema mantém o valor ausente e apenas sinaliza `MissingTaxData`, sem derivar ou preencher nenhum valor fiscal

#### Scenario: Sem superfícies fora do MVP
- **WHEN** o contrato da API e as rotas web do EP-107 são inspecionados
- **THEN** não existem rotas mobile, endpoints de exportação CSV/PDF, vínculo ao Catalog nem operações multi-tenant/owner
