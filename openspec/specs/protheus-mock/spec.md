# protheus-mock Specification

## Purpose
Fornecer um mock isolado do ERP Protheus para demonstrar, sem credenciais ou dados reais, o contrato de consulta, a idempotência de criação de pedidos e a rejeição de dados fiscais inválidos na fronteira com o ERP.

## Requirements

### Requirement: Consulta de pedidos e clientes no mock
O mock Protheus SHALL disponibilizar `GET /mock/protheus/pedidos` e `GET /mock/protheus/clientes` retornando `200` com dados estáticos realistas e respeitando os formatos já publicados para pedidos (com itens) e clientes. Rotas desconhecidas MUST retornar `404`.

#### Scenario: Consultar pedidos
- **WHEN** `GET /mock/protheus/pedidos` é chamado
- **THEN** o mock responde 200 com a lista de pedidos, incluindo número, cliente e itens

#### Scenario: Consultar clientes
- **WHEN** `GET /mock/protheus/clientes` é chamado
- **THEN** o mock responde 200 com a lista de clientes, incluindo código, nome e documento

#### Scenario: Rota desconhecida
- **WHEN** uma rota inexistente do mock é chamada
- **THEN** o mock responde 404

### Requirement: Criação idempotente de pedido no mock
O mock SHALL expor `POST /mock/protheus/pedidos` exigindo o cabeçalho `Idempotency-Key` não vazio e um payload válido de pedido (cliente, loja e itens com produto, quantidade e preço unitário positivos). A primeira requisição válida com uma chave MUST retornar `201` com o pedido criado e um identificador; uma repetição com a mesma chave e o mesmo payload MUST retornar `200` com o mesmo recurso e o cabeçalho `Idempotent-Replay: true`; a mesma chave com payload diferente MUST retornar `409` com `{ "errors": [...] }`. Requisições sem chave ou com payload inválido MUST retornar `400` com a lista completa de erros. O estado idempotente MUST ser mantido em memória no processo, sem persistência externa.

#### Scenario: Primeira criação de pedido
- **WHEN** um pedido válido é enviado com uma chave de idempotência nova
- **THEN** o mock responde 201 com o pedido criado e seu identificador

#### Scenario: Replay idempotente
- **WHEN** o mesmo pedido é reenviado com a mesma chave e o mesmo payload
- **THEN** o mock responde 200 com o mesmo pedido e o cabeçalho `Idempotent-Replay: true`, sem criar outro pedido

#### Scenario: Conflito de idempotência
- **WHEN** a mesma chave é reutilizada com um payload diferente
- **THEN** o mock responde 409 com a lista de erros em `{ "errors": [...] }`

#### Scenario: Chave ausente
- **WHEN** o pedido é enviado sem o cabeçalho `Idempotency-Key` ou com valor em branco
- **THEN** o mock responde 400 com `{ "errors": [...] }` e não cria o pedido

#### Scenario: Payload inválido acumula erros
- **WHEN** o pedido não informa cliente, loja ou itens válidos
- **THEN** o mock responde 400 com todas as mensagens de validação em `errors` e não cria o pedido

### Requirement: Validação fiscal simulada no mock
O mock SHALL expor `POST /mock/protheus/fiscal/validar` exigindo os dados fiscais fornecidos pela fonte: `NCM` (8 dígitos numéricos), `EAN` (8, 12, 13 ou 14 dígitos numéricos) e `CSOSN` (3 dígitos numéricos). O mock MUST NOT preencher valores padrão nem inventar dados fiscais. Quando todos os campos forem válidos, MUST retornar `200` com o status de aprovação e os dados recebidos; quando ausentes ou inválidos, MUST retornar `422` com a lista completa de erros em `{ "errors": [...] }`.

#### Scenario: Dados fiscais válidos
- **WHEN** a validação recebe `NCM`, `EAN` e `CSOSN` válidos
- **THEN** o mock responde 200 com status de aprovação e os valores fornecidos

#### Scenario: Dados fiscais ausentes ou inválidos
- **WHEN** um ou mais campos fiscais estão ausentes, vazios ou fora do formato
- **THEN** o mock responde 422 com todas as mensagens em `errors` e não substitui os valores por padrões

### Requirement: Isolamento e determinismo do mock
O mock Protheus SHALL permanecer em crate isolado, sem dependência de domínio da API, sem credenciais reais e com dados fictícios; suas rotas MUST ser cobertas por testes determinísticos e seu contrato MUST ser compatível com o uso pela trilha Protheus e pelo Gateway.

#### Scenario: Testes do mock isolados
- **WHEN** `cargo test -p mock-protheus` é executado
- **THEN** os testes de consulta, idempotência, validação fiscal e rota desconhecida passam sem depender de serviços externos
