# observability Specification

## Purpose
Permitir a operação e o monitoramento do Portfolio Hub por meio de health check, métricas Prometheus avançadas, propagação W3C de traces, logs estruturados correlacionados, spans de negócio padronizados e painel web operacional.

## Requirements

### Requirement: Health check público e rápido
O sistema SHALL manter `GET /health` público, respondendo 200 com `{"status":"ok"}`, sem exigir autenticação e sem acessar banco de dados.

#### Scenario: Health check disponível
- **WHEN** `GET /health` é chamado sem token
- **THEN** a API responde 200 com corpo `{"status":"ok"}` em menos de 20 ms localmente

### Requirement: Métricas Prometheus por rota
O sistema SHALL expor publicamente `GET /metrics` em formato de texto Prometheus (status 200), com contadores de requisições rotulados por método, rota e status HTTP. Cada requisição atendida pelo roteador MUST atualizar os contadores da rota correspondente. O sistema MUST emitir também o histograma `http_request_duration_seconds` (rótulos `method`, `route`, `status`; séries `_bucket{le=...}`, `_sum` e `_count`) com buckets cumulativos configuráveis, o gauge `http_requests_in_flight{method,route}` com as requisições em andamento naquele instante e os gauges de processo `process_start_time_seconds` e `app_info{service,version}` (valor `1`). Rotas devem ser agrupadas pelo template (`MatchedPath`, fallback `unmatched`) para manter baixa cardinalidade, e os middlewares de telemetria MUST NOT alterar status HTTP nem corpo das respostas.

#### Scenario: Métricas após chamadas às rotas
- **WHEN** uma rota como `GET /health` ou `GET /api/showcase` é chamada e depois `GET /metrics` é consultado
- **THEN** a resposta contém a métrica `http_requests_total` com método, rota e status compatíveis com a chamada realizada

#### Scenario: Métricas sem autenticação
- **WHEN** `GET /metrics` é chamado sem token
- **THEN** a API responde 200 sem solicitar credenciais

#### Scenario: Rotas não encontradas são observadas
- **WHEN** uma requisição para rota inexistente é feita
- **THEN** os contadores continuam sendo atualizados sem falhar o tratamento da resposta 404

#### Scenario: Histograma de latência com buckets cumulativos
- **WHEN** uma rota é chamada e depois `GET /metrics` é consultado
- **THEN** a resposta contém `# TYPE http_request_duration_seconds histogram`, séries `http_request_duration_seconds_bucket{method=...,route=...,status=...,le="<bucket>"}` cumulativas e não decrescentes ao longo dos buckets, e `http_request_duration_seconds_sum`/`http_request_duration_seconds_count` coerentes com as chamadas

#### Scenario: Buckets de latência configuráveis
- **WHEN** `METRICS_LATENCY_BUCKETS=0.1,0.5,1` é configurado
- **THEN** o histograma passa a expor os limites `le="0.1"`, `le="0.5"`, `le="1"` e `le="+Inf"` (além de `_sum`/`_count`)

#### Scenario: Requisições em voo
- **WHEN** uma requisição está em processamento e outra consulta `GET /metrics`
- **THEN** `http_requests_in_flight` para a rota em andamento é maior que zero enquanto ela não termina e retorna a zero após a conclusão, inclusive quando a resposta é um erro

#### Scenario: Métricas de processo
- **WHEN** `GET /metrics` é consultado
- **THEN** a resposta contém `process_start_time_seconds` com valor positivo e `app_info{service="<OTEL_SERVICE_NAME ou portfolio-api>",version="<versão>"} 1`

### Requirement: Traces em todas as rotas HTTP
O sistema SHALL emitir um span estruturado para 100% das requisições HTTP, contendo método, rota template, status, duração, `trace_id` e `span_id`. A exportação OpenTelemetry MUST ser configurável por variável de ambiente e operar como no-op quando não houver coletor configurado, sem afetar as respostas da API. Quando habilitada, a exportação MUST usar o `service.name` configurado, incluir `service.version` no recurso e aplicar a taxa de amostragem configurada respeitando o contexto de parent (`ParentBased`).

#### Scenario: Span emitido por requisição
- **WHEN** qualquer requisição HTTP é processada pela API
- **THEN** um span de trace é criado para o método/rota com status, duração, `trace_id` (32 hex) e `span_id` (16 hex) registrados

#### Scenario: Span de rota dinâmica usa template
- **WHEN** uma requisição para uma rota dinâmica como `GET /api/projects/{id}` é processada
- **THEN** o campo de rota do span contém o template `/api/projects/{id}` e não o valor concreto do identificador

#### Scenario: Exportação desabilitada por padrão em dev
- **WHEN** nenhuma variável de endpoint OTLP está definida
- **THEN** o tracing estruturado continua ativo e a API responde normalmente sem tentar exportar spans

#### Scenario: Observabilidade não altera o contrato HTTP
- **WHEN** uma requisição válida ou inválida passa pelos middlewares de telemetria
- **THEN** status HTTP e corpo da resposta permanecem idênticos aos definidos pelos BCs

### Requirement: Propagação W3C Trace Context entre serviços
O sistema SHALL aceitar o header `traceparent` no formato W3C Trace Context (`<versão>-<trace-id>-<parent-id>-<flags>`, versão `00`, `trace-id` com 32 hexadecimais não nulos e `parent-id` com 16 hexadecimais não nulos). Quando o header for válido, o trace-id MUST ser reutilizado como contexto da requisição; quando estiver ausente ou inválido, o sistema MUST gerar um novo `trace-id`/`span-id` W3C válidos sem rejeitar a requisição. Toda resposta HTTP MUST incluir o header aditivo `X-Trace-Id` com o `trace-id` (32 hex minúsculos) usado na requisição. O ACL HTTP do Gateway MUST propagar `traceparent` às chamadas ao Protheus mock com o mesmo `trace-id` e um `span-id` filho válido.

#### Scenario: Traceparent válido é reutilizado
- **WHEN** uma requisição chega com `traceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01`
- **THEN** a resposta inclui `X-Trace-Id: 4bf92f3577b34da6a3ce929d0e0e4736` e os spans/logs daquela requisição usam o mesmo `trace_id`

#### Scenario: Ausência de traceparent gera contexto novo
- **WHEN** uma requisição chega sem header `traceparent`
- **THEN** a resposta inclui `X-Trace-Id` com 32 hexadecimais válidos e não nulos, e a requisição é atendida normalmente

#### Scenario: Traceparent inválido é ignorado
- **WHEN** uma requisição chega com `traceparent` com versão desconhecida, tamanho incorreto, caracteres não hexadecimais ou IDs todos zero
- **THEN** o sistema gera um novo `trace-id` válido, ignora o valor inválido, responde com `X-Trace-Id` coerente e mantém status/corpo originais da rota

#### Scenario: Propagação para o Protheus mock
- **WHEN** o Gateway consulta o Protheus mock (cache miss) dentro de uma requisição com `traceparent` válido
- **THEN** a chamada upstream recebe `traceparent` com o mesmo `trace-id` da requisição e um `parent-id` (span filho) diferente e válido

#### Scenario: Header aditivo não quebra respostas
- **WHEN** qualquer rota (sucesso, 4xx ou 5xx) é chamada
- **THEN** além do header `X-Trace-Id`, status e corpo permanecem idênticos aos definidos sem a propagação

### Requirement: Logs estruturados correlacionados a traces
O sistema SHALL permitir escolher o formato dos logs locais via `LOG_FORMAT` (`text` ou `json`, default `text`). No formato `json`, cada evento MUST ser uma linha JSON válida com campos estruturados. Eventos emitidos durante uma requisição HTTP (inclusive os de conclusão da requisição com método, rota, status e latência em ms) MUST carregar `trace_id` e `span_id` coerentes com o contexto W3C da requisição; requisições concorrentes MUST manter contextos isolados sem vazar `trace_id` entre si. Eventos fora de uma requisição não MUST carregar ids de uma requisição anterior.

#### Scenario: JSON com correlação de trace
- **WHEN** `LOG_FORMAT=json` está ativo e uma requisição é feita com `traceparent` válido
- **THEN** os eventos de log emitidos durante a requisição são JSON válidos contendo `trace_id` igual ao trace-id recebido e `span_id` de 16 hexadecimais, e o evento de conclusão contém `method`, `route`, `status` e `latency_ms`

#### Scenario: Formato texto mantém correlação
- **WHEN** `LOG_FORMAT=text` (default) está ativo e uma requisição é feita
- **THEN** os logs continuam legíveis em texto e incluem `trace_id` e `span_id` da requisição

#### Scenario: Requisições concorrentes não misturam contexto
- **WHEN** duas requisições concorrentes chegam com `traceparent` de trace-ids diferentes
- **THEN** cada evento de log de cada requisição carrega apenas o `trace_id` correspondente ao seu próprio contexto

#### Scenario: Contexto não vaza para tarefas fora de requisição
- **WHEN** um log é emitido fora de um span de requisição (ex.: tarefa de background sem span pai)
- **THEN** o evento não carrega `trace_id`/`span_id` de uma requisição HTTP anterior

### Requirement: Spans de negócio padronizados nos módulos R1
O sistema SHALL emitir spans de tracing nomeados e com atributos estáveis para os fluxos dos módulos R1: `bulk_job` (`job_id`, `status`), `flag_evaluate` (`environment`, `key`, `result`), `flag_change` (`action`, `flag_id`), `pdf_generate` (`template`, `status`, `pages`, `bytes`) e `gateway_protheus` (`resource` = `pedidos`|`clientes`, `cache` = `HIT`|`MISS`, `upstream_status` quando houver chamada upstream). Quando executados dentro de uma requisição HTTP, esses spans MUST ser filhos do span da requisição (herdando o `trace_id`). Falhas de negócio ou de infraestrutura nesses fluxos MUST marcar o span como erro (`error=true` e/ou status de erro OTel) e registrar evento de erro com o motivo.

#### Scenario: Span do Gateway com cache e upstream
- **WHEN** uma consulta autenticada ao Gateway é executada com cache miss e resposta 200 do upstream
- **THEN** o span `gateway_protheus` contém `resource` correspondente, `cache="MISS"`, `upstream_status="200"` e o mesmo `trace_id` da requisição

#### Scenario: Spans de negócio herdam o trace da requisição
- **WHEN** uma requisição HTTP com `traceparent` válido dispara avaliação de feature flag, geração de PDF ou processamento de job em lote
- **THEN** os spans `flag_evaluate`/`pdf_generate`/`bulk_job` compartilham o `trace_id` da requisição e expõem seus atributos obrigatórios

#### Scenario: Falha marca o span como erro
- **WHEN** o upstream do Gateway está indisponível durante uma consulta autenticada
- **THEN** o span `gateway_protheus` é marcado com erro e registra evento de erro, mantendo a resposta HTTP de erro já definida pelo módulo (502/503)

### Requirement: Configuração validada de observabilidade
O sistema SHALL carregar a configuração de observabilidade do ambiente com validação estrita e impedir a inicialização quando algum valor for inválido: `LOG_FORMAT` (`text`|`json` case-insensitive, default `text`), `METRICS_LATENCY_BUCKETS` (lista separada por vírgula de números positivos finitos em ordem estritamente crescente, default `0.005,0.01,0.025,0.05,0.1,0.25,0.5,1,2.5,5,10`), `OTEL_SAMPLE_RATIO` (número decimal em `0..=1`, default `1.0`), `OTEL_EXPORTER_OTLP_ENDPOINT` (opcional; vazio/em branco equivale a ausente) e `OTEL_SERVICE_NAME` (default `portfolio-api`).

#### Scenario: Defaults na ausência de variáveis
- **WHEN** nenhuma variável de observabilidade está definida
- **THEN** a configuração assume `LOG_FORMAT=text`, os buckets default, `OTEL_SAMPLE_RATIO=1.0`, endpoint OTLP ausente (no-op) e `OTEL_SERVICE_NAME=portfolio-api`

#### Scenario: Valores customizados válidos
- **WHEN** `LOG_FORMAT=JSON`, `METRICS_LATENCY_BUCKETS=0.05,0.2,1.5`, `OTEL_SAMPLE_RATIO=0.25` e `OTEL_SERVICE_NAME=portfolio-api-homolog` são definidos
- **THEN** a configuração é aceita com esses valores normalizados

#### Scenario: Valores inválidos impedem o boot
- **WHEN** `LOG_FORMAT=xml`, `METRICS_LATENCY_BUCKETS` contém valor não numérico/zero/negativo/fora de ordem ou `OTEL_SAMPLE_RATIO` está fora de `0..=1`
- **THEN** o carregamento da configuração falha com erro explícito indicando a variável inválida

### Requirement: Painel web de observabilidade
O web admin SHALL oferecer a rota protegida `/observability` (exigindo sessão autenticada) que consulta `/health` e `/metrics` da API e apresenta: status do health, total de requisições, taxa de erro (respostas 5xx), latência média e p95 (derivada do histograma), requisições em voo, tabela por rota/método/status com contagens e os contadores de negócio de bulk, feature flags e PDF quando presentes. A página MUST permitir atualizar os dados sob demanda, exibir estado de carregamento e mostrar a lista completa de erros (RN-008) quando a consulta falhar, sem quebrar a página para métricas ausentes ou linhas desconhecidas. O shell admin MUST incluir o item "Observabilidade" apontando para `/observability`.

#### Scenario: Acesso anônimo redireciona para login
- **WHEN** um usuário sem sessão acessa `/observability`
- **THEN** a página não exibe dados de observabilidade e aplica o guard de autenticação existente

#### Scenario: Resumo operacional renderizado
- **WHEN** um usuário autenticado abre `/observability` e a API responde `/health` com `{"status":"ok"}` e `/metrics` com contadores, histograma e gauge válidos
- **THEN** a página exibe status `ok`, totais de requisição/erro, taxa de erro, latência média/p95, requisições em voo e a tabela por rota/status coerentes com as métricas

#### Scenario: Atualização manual dos dados
- **WHEN** o usuário clica em atualizar após novas requisições na API
- **THEN** os valores exibidos são recarregados de `/metrics` e refletem os novos dados

#### Scenario: Erro ou métricas parciais
- **WHEN** `/metrics` ou `/health` falha ou retorna apenas parte das métricas esperadas
- **THEN** a página exibe os erros completos retornados pela API (quando houver) e renderiza valores neutros (ex.: zero/“—”) para as métricas ausentes, sem falhar a navegação

#### Scenario: Navegação no shell admin
- **WHEN** o shell admin é renderizado para qualquer página autenticada
- **THEN** a navegação contém o item "Observabilidade" apontando para `/observability`
