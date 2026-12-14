# observability Specification

## Purpose
Permitir a operação e o monitoramento do Portfolio Hub por meio de health check, métricas Prometheus por rota e traces distribuídos em todas as requisições HTTP.

## Requirements

### Requirement: Health check público e rápido
O sistema SHALL manter `GET /health` público, respondendo 200 com `{"status":"ok"}`, sem exigir autenticação e sem acessar banco de dados.

#### Scenario: Health check disponível
- **WHEN** `GET /health` é chamado sem token
- **THEN** a API responde 200 com corpo `{"status":"ok"}` em menos de 20 ms localmente

### Requirement: Métricas Prometheus por rota
O sistema SHALL expor publicamente `GET /metrics` em formato de texto Prometheus (status 200), com contadores de requisições rotulados por método, rota e status HTTP. Cada requisição atendida pelo roteador MUST atualizar os contadores da rota correspondente.

#### Scenario: Métricas após chamadas às rotas
- **WHEN** uma rota como `GET /health` ou `GET /api/showcase` é chamada e depois `GET /metrics` é consultado
- **THEN** a resposta contém a métrica `http_requests_total` com método, rota e status compatíveis com a chamada realizada

#### Scenario: Métricas sem autenticação
- **WHEN** `GET /metrics` é chamado sem token
- **THEN** a API responde 200 sem solicitar credenciais

#### Scenario: Rotas não encontradas são observadas
- **WHEN** uma requisição para rota inexistente é feita
- **THEN** os contadores continuam sendo atualizados sem falhar o tratamento da resposta 404

### Requirement: Traces em todas as rotas HTTP
O sistema SHALL emitir um span estruturado para 100% das requisições HTTP, contendo método, rota, status e duração. A exportação OpenTelemetry MUST ser configurável por variável de ambiente e operar como no-op quando não houver coletor configurado, sem afetar as respostas da API.

#### Scenario: Span emitido por requisição
- **WHEN** qualquer requisição HTTP é processada pela API
- **THEN** um span de trace é criado para o método/rota com status e duração registrados

#### Scenario: Exportação desabilitada por padrão em dev
- **WHEN** nenhuma variável de endpoint OTLP está definida
- **THEN** o tracing estruturado continua ativo e a API responde normalmente sem tentar exportar spans

#### Scenario: Observabilidade não altera o contrato HTTP
- **WHEN** uma requisição válida ou inválida passa pelos middlewares de telemetria
- **THEN** status HTTP e corpo da resposta permanecem idênticos aos definidos pelos BCs
