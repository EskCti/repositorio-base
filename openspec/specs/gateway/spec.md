# gateway Specification

## Purpose
Disponibilizar um API Gateway autenticado para consultas ao Protheus mock, aplicando ACL, rate limiting por usuário e cache de respostas antes de expor os dados aos consumidores.

## Requirements

### Requirement: Proxy autenticado do Protheus via ACL
O sistema SHALL expor `GET /api/gateway/protheus/pedidos` e `GET /api/gateway/protheus/clientes` protegidos por Bearer JWT emitido pelo Identity. Requisições sem token válido MUST retornar 401 com `{ "errors": [...] }`. O payload externo do Protheus mock MUST ser traduzido por ACL para um contrato interno estável antes de ser retornado.

#### Scenario: Acesso sem token
- **WHEN** `GET /api/gateway/protheus/pedidos` é chamado sem `Authorization`
- **THEN** a API responde 401 com a lista de erros e não consulta o upstream

#### Scenario: Consulta autenticada de pedidos
- **WHEN** um usuário autenticado (`admin` ou `member`) chama `GET /api/gateway/protheus/pedidos`
- **THEN** a API responde 200 com pedidos traduzidos para o contrato interno (`page`, `total_pages`, `orders` com `number`, `branch`, `customer_code`, `issue_date`, `total_value`, `status` e `items`)

#### Scenario: Consulta autenticada de clientes
- **WHEN** um usuário autenticado chama `GET /api/gateway/protheus/clientes`
- **THEN** a API responde 200 com clientes traduzidos para o contrato interno (`page`, `total_pages`, `customers` com `code`, `store`, `name`, `tax_id`, `city`, `state` e `status`)

#### Scenario: Falha do upstream
- **WHEN** o Protheus mock está indisponível ou retorna erro ao ser consultado
- **THEN** a API responde 502 com `{ "errors": [...] }` sem expor detalhes internos do upstream

### Requirement: Rate limiting por usuário autenticado
O sistema SHALL aplicar rate limiting em janela fixa por usuário (`sub` do JWT), com limite e janela configuráveis por ambiente. Requisições dentro do limite MUST prosseguir; ao exceder, a API MUST retornar 429 com `{ "errors": [...] }` e cabeçalho `Retry-After` em segundos. O limite de um usuário MUST NOT afetar outro usuário.

#### Scenario: Requisição dentro do limite
- **WHEN** o usuário faz requisições até o limite configurado na janela atual
- **THEN** todas recebem processamento normal (200)

#### Scenario: Limite excedido
- **WHEN** o usuário excede o número máximo de requisições na janela
- **THEN** a API responde 429 com `{ "errors": [...] }` e `Retry-After`

#### Scenario: Isolamento por usuário
- **WHEN** um usuário atingiu o limite e outro usuário ainda não atingiu
- **THEN** o segundo usuário continua recebendo 200

### Requirement: Cache de respostas GET
O sistema SHALL armazenar em cache respostas 200 das consultas GET por rota e query string por um TTL configurável, indicando `X-Cache: MISS` na origem e `X-Cache: HIT` quando servida do cache. Respostas de erro MUST NOT ser armazenadas.

#### Scenario: Segunda chamada usa cache
- **WHEN** o mesmo usuário repete uma consulta que obteve 200 dentro do TTL
- **THEN** a segunda resposta é servida do cache com `X-Cache: HIT` sem nova chamada ao upstream

#### Scenario: Cache expirado ou erro não cacheado
- **WHEN** o TTL expira ou a consulta ao upstream falha
- **THEN** a próxima consulta volta ao upstream e o erro não é armazenado em cache

### Requirement: Documentação e observabilidade do Gateway
Os endpoints do Gateway SHALL aparecer no contrato OpenAPI consolidado em `/api-docs/openapi.json`/`/docs` com segurança Bearer e MUST ser observados pela telemetria transversal (métricas e traces por rota).

#### Scenario: Documentação inclui o Gateway
- **WHEN** o documento OpenAPI é consultado sem token
- **THEN** ele contém `/api/gateway/protheus/pedidos` e `/api/gateway/protheus/clientes` com o esquema `bearer_auth`

#### Scenario: Métricas contabilizam rotas do Gateway
- **WHEN** uma rota do Gateway é chamada e depois `GET /metrics` é consultado
- **THEN** `http_requests_total` contém um contador com a rota do Gateway chamada
