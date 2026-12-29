# protheus-track Specification

## Purpose
Oferecer a trilha pública "Modernização Protheus" no Portfolio Hub, ligando as entradas `21..24` do Showcase às skills de método Protheus e a uma prova viva contra o mock Protheus (contrato, idempotência e erro fiscal simulado), entendível em uma única tela.

## Requirements

### Requirement: Catálogo público da trilha Modernização Protheus
O sistema SHALL expor a trilha pública "Modernização Protheus" com quatro passos ordenados: `21` API REST TLPP, `22` Portal do cliente, `23` Modernização strangler e `24` Integração Protheus × marketplaces. Cada passo MUST conter número da ideia, título, problema, método (skills Protheus) e prova, além da referência ao detalhe da entrada no Showcase. O catálogo MUST ser versionado e composto com as entradas `21..24` do Showcase; a trilha MUST ser legível sem autenticação e MUST continuar apresentando os quatro passos mesmo quando a prova viva estiver indisponível.

#### Scenario: Leitura pública da trilha
- **WHEN** a trilha é consultada sem token
- **THEN** a resposta contém os quatro passos na ordem 21, 22, 23, 24, cada um com problema, método e prova

#### Scenario: Método cita as skills Protheus
- **WHEN** os passos da trilha são carregados
- **THEN** o conjunto de métodos referencia as skills `req-protheus-discovery`, `req-protheus-migration-strategy`, `backend-protheus-api-tlpp`, `core-protheus-anticorruption` e `test-protheus-contract`

#### Scenario: Trilha sem entradas semeadas
- **WHEN** as entradas `21..24` do Showcase não existem na base
- **THEN** a trilha ainda responde com os quatro passos do catálogo curado, sem erro

#### Scenario: Entradas do Showcase complementam os passos
- **WHEN** as entradas `21..24` existem no Showcase
- **THEN** os passos refletem o título, o status e o caminho de detalhe das entradas correspondentes

### Requirement: Prova viva do mock Protheus
O sistema SHALL demonstrar, por meio de chamadas reais ao mock Protheus no momento da consulta, três provas: contrato (consulta de pedidos e clientes), idempotência (criação de pedido com `Idempotency-Key`, com primeira criação `201` e replay idêntico `200` retornando o mesmo recurso) e erro fiscal simulado (validação fiscal com `NCM`/`EAN`/`CSOSN` fornecidos pela fonte, retornando `422` com `{ "errors": [...] }` quando ausentes ou inválidos). A prova MUST refletir o resultado real das chamadas, MUST NOT inventar valores fiscais e MUST, em indisponibilidade ou timeout do mock, reportar `proof.status = "Unavailable"` com descrição/lista de erros mantendo a trilha com resposta `200`.

#### Scenario: Prova disponível
- **WHEN** o mock Protheus responde normalmente às três provas
- **THEN** a trilha retorna `proof.status = "Available"` com os resultados de contrato, idempotência (`201` na primeira chamada e `200` no replay com o mesmo recurso) e erro fiscal (`422` com erros)

#### Scenario: Mock indisponível
- **WHEN** o mock Protheus está fora do ar ou excede o timeout
- **THEN** `GET /api/protheus-track` responde 200 com `proof.status = "Unavailable"`, erros preenchidos e os quatro passos presentes

#### Scenario: Erro fiscal não inventa dados
- **WHEN** a prova fiscal é executada
- **THEN** o sistema não preenche `NCM`/`EAN`/`CSOSN` válidos por conta própria e exibe os erros retornados pelo mock quando os dados fornecidos estão ausentes ou inválidos

#### Scenario: Idempotência demonstrável
- **WHEN** a prova de idempotência envia duas criações com a mesma chave de idempotência e o mesmo payload
- **THEN** o mock responde `201` na primeira e `200` na segunda, com o mesmo identificador de pedido

### Requirement: Contrato REST da trilha
O sistema SHALL expor `GET /api/protheus-track` de forma pública, sem parâmetros, retornando `200` com os passos da trilha e o bloco de prova viva. A rota MUST estar documentada no contrato OpenAPI consolidado (`/docs` e `/api-docs/openapi.json`) e MUST ser observada pela telemetria transversal por rota. Em falha interna inesperada (por exemplo, catálogo da trilha inválido), a API MUST responder `500` com `{ "errors": [...] }`; indisponibilidade do mock não é erro `5xx`.

#### Scenario: Contrato público sem token
- **WHEN** `GET /api/protheus-track` é chamado sem `Authorization`
- **THEN** a API responde 200 com o contrato da trilha

#### Scenario: Documentação inclui a trilha
- **WHEN** o documento OpenAPI é consultado sem token
- **THEN** ele contém `/api/protheus-track` sem exigir Bearer

#### Scenario: Métricas contabilizam a trilha
- **WHEN** a rota da trilha é chamada e depois `GET /metrics` é consultado
- **THEN** `http_requests_total` contém um contador com a rota da trilha

### Requirement: Web da trilha Protheus
O web SHALL oferecer a página pública `/protheus` que apresenta, em uma única tela, os quatro passos (problema → método → prova) e o bloco de prova viva, com links para o detalhe de cada entrada no Showcase (`/showcase/{idea}`) e para `/docs`. A página MUST exibir estados de carregamento e erro, MUST mostrar um aviso claro quando a prova estiver indisponível e MUST exibir a lista completa de erros em falhas da API (RN-008). O shell admin MUST oferecer o item de navegação "Trilha Protheus".

#### Scenario: Página pública da trilha
- **WHEN** um visitante sem sessão acessa `/protheus`
- **THEN** a página exibe os quatro passos com problema, método e prova, o bloco de prova viva e os links para Showcase e `/docs`

#### Scenario: Prova viva indisponível na página
- **WHEN** a resposta da trilha indica `proof.status = "Unavailable"`
- **THEN** a página exibe o aviso de indisponibilidade sem ocultar os passos

#### Scenario: Falha da API na trilha
- **WHEN** a consulta à trilha falha com múltiplos erros
- **THEN** a página exibe todas as mensagens de erro recebidas
