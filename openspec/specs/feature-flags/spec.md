# feature-flags Specification

## Purpose
Gerenciar feature flags por ambiente com controle de acesso, rollout percentual determinístico, allowlist de subjects, auditoria e avaliação rápida em cache, expondo API autenticada e superfície web admin para operação.

## Requirements

### Requirement: Gestão autenticada e RBAC de feature flags
O sistema SHALL exigir Bearer JWT válido em todos os endpoints de feature flags, retornando 401 com `{ "errors": [...] }` quando ausente ou inválido. Criação, atualização e arquivamento MUST ser permitidos apenas para usuários com papel `admin`; usuários `member` MUST receber 403 com `{ "errors": [...] }` nessas operações. Listagem, detalhe, histórico e avaliação MUST ser acessíveis a qualquer usuário autenticado. A criação MUST retornar 201 com a flag criada em status `Active`; chave duplicada no mesmo ambiente MUST retornar 409 com `{ "errors": [...] }`.

#### Scenario: Admin cria flag
- **WHEN** um usuário `admin` envia `POST /api/flags` com `key`, `environment`, `name`, `enabled`, `rollout_percentage` e `target_subjects` válidos
- **THEN** a API responde 201 com a flag criada em status `Active` e os dados persistidos

#### Scenario: Member tenta criar flag
- **WHEN** um usuário `member` envia `POST /api/flags`
- **THEN** a API responde 403 com `{ "errors": [...] }` e nenhuma flag é criada

#### Scenario: Chave duplicada no ambiente
- **WHEN** um `admin` cria uma flag com `(environment, key)` já existente
- **THEN** a API responde 409 com `{ "errors": [...] }` e a flag original permanece inalterada

#### Scenario: Requisição sem token
- **WHEN** qualquer endpoint de feature flags é chamado sem `Authorization`
- **THEN** a API responde 401 com `{ "errors": [...] }`

### Requirement: Validação acumulada e invariantes da flag
O sistema SHALL validar a flag acumulando **todos** os erros de entrada (RN-008) e retornar 400 com `{ "errors": [...] }` quando houver qualquer violação. `key` MUST ter 1 a 64 caracteres no padrão `[a-z0-9._-]`; `name` MUST ter 2 a 120 caracteres; `description` MUST ter no máximo 500 caracteres; `environment` MUST ser `development`, `staging` ou `production`; `rollout_percentage` MUST estar entre 0 e 100; `target_subjects` MUST conter até 500 itens não vazios de até 100 caracteres, sem duplicatas. `key` e `environment` MUST ser imutáveis após a criação e MUST NOT ser alterados por atualização.

#### Scenario: Múltiplos erros na criação
- **WHEN** um `admin` envia `key` com caracteres inválidos, `rollout_percentage = 150` e `name` vazio
- **THEN** a API responde 400 com os três erros na lista `errors`

#### Scenario: Allowlist com duplicatas
- **WHEN** `target_subjects` contém o mesmo subject duas vezes (considerando trim e caixa)
- **THEN** a API responde 400 com erro indicando duplicidade e nenhuma flag é criada

#### Scenario: Tentativa de alterar chave ou ambiente
- **WHEN** um `admin` envia `PUT /api/flags/{id}` com `key` ou `environment` diferentes dos atuais
- **THEN** a API responde 400 e a flag permanece inalterada

### Requirement: Atualização, arquivamento e histórico de auditoria
O sistema SHALL permitir que um `admin` atualize `name`, `description`, `enabled`, `rollout_percentage` e `target_subjects` de uma flag `Active` via `PUT /api/flags/{id}`, e que a arquive via `POST /api/flags/{id}/archive`. Uma flag `Archived` MUST NOT aceitar atualização nem novo arquivamento, retornando 409 com `{ "errors": [...] }`. Toda criação, atualização e arquivamento MUST registrar uma entrada de auditoria com ação, ator, data/hora e snapshot do estado resultante. O histórico MUST ser consultável paginado em `GET /api/flags/{id}/history` (mais recente primeiro) e flags inexistentes MUST retornar 404.

#### Scenario: Atualização bem-sucedida
- **WHEN** um `admin` atualiza `enabled`, `rollout_percentage` e `target_subjects` de uma flag `Active`
- **THEN** a API responde 200 com o estado atualizado e uma nova entrada `updated` no histórico

#### Scenario: Arquivamento
- **WHEN** um `admin` arquiva uma flag `Active`
- **THEN** a API responde 200 com status `Archived` e uma entrada `archived` no histórico

#### Scenario: Mutação em flag arquivada
- **WHEN** um `admin` tenta atualizar ou arquivar novamente uma flag `Archived`
- **THEN** a API responde 409 com `{ "errors": [...] }` e a flag permanece arquivada

#### Scenario: Flag inexistente
- **WHEN** o usuário consulta detalhe, histórico, atualização ou arquivamento de um `id` desconhecido
- **THEN** a API responde 404 com `{ "errors": [...] }`

#### Scenario: Histórico paginado
- **WHEN** a flag possui mais entradas de auditoria do que o `per_page` solicitado
- **THEN** `GET /api/flags/{id}/history` retorna a página solicitada com `items`, `page`, `per_page` e `total`, em ordem decrescente de data

### Requirement: Consulta e filtros de flags
O sistema SHALL expor `GET /api/flags` paginado com filtros opcionais `environment`, `status` (`active`/`archived`) e `q` (busca textual em `key` e `name`, case-insensitive), ordenado por `updated_at` decrescente, e `GET /api/flags/{id}` para detalhe. A listagem MUST retornar `items`, `page`, `per_page` e `total`; valores inválidos de filtro ou paginação MUST retornar 400 com `{ "errors": [...] }`. O detalhe MUST incluir `id`, `key`, `environment`, `name`, `description`, `enabled`, `rollout_percentage`, `target_subjects`, `status`, `created_by`, `updated_by`, `created_at` e `updated_at`.

#### Scenario: Listagem paginada
- **WHEN** um usuário autenticado consulta `GET /api/flags?page=1&per_page=20`
- **THEN** a API responde 200 com `items`, `page`, `per_page` e `total`

#### Scenario: Filtro por ambiente e status
- **WHEN** o usuário consulta `GET /api/flags?environment=production&status=active`
- **THEN** apenas flags do ambiente `production` em status `active` são retornadas

#### Scenario: Busca textual
- **WHEN** o usuário consulta `GET /api/flags?q=batch`
- **THEN** são retornadas flags cujo `key` ou `name` contém `batch` ignorando caixa

#### Scenario: Filtro inválido
- **WHEN** o usuário consulta `GET /api/flags?status=unknown`
- **THEN** a API responde 400 com `{ "errors": [...] }`

### Requirement: Avaliação determinística de flag
O sistema SHALL avaliar uma flag em `GET /api/flags/evaluate/{environment}/{key}` com parâmetro opcional `subject`, exigindo Bearer JWT. A avaliação MUST retornar 200 com `{ key, environment, enabled, reason }` e MUST resolver na seguinte ordem: flag inexistente → `enabled = false`, `reason = "FlagNotFound"`; flag `Archived` → `false`, `"FlagArchived"`; flag desabilitada → `false`, `"FlagDisabled"`; subject presente na allowlist → `true`, `"TargetMatch"`. Fora disso, com `subject`: o bucket determinístico do par `(environment, key, subject)` no intervalo 0..99 menor que `rollout_percentage` resulta em `true`/`"RolloutIncluded"`, caso contrário `false`/`"RolloutExcluded"`. Sem `subject`: `rollout_percentage = 100` resulta em `true`/`"RolloutIncluded"`, `rollout_percentage = 0` resulta em `false`/`"RolloutExcluded"` e valores intermediários resultam em `false`/`"SubjectRequired"`. A mesma entrada MUST produzir sempre o mesmo resultado.

#### Scenario: Subject na allowlist
- **WHEN** a flag está habilitada e o `subject` informado está em `target_subjects`
- **THEN** a resposta é `enabled = true` com `reason = "TargetMatch"`

#### Scenario: Rollout percentual determinístico
- **WHEN** a flag está habilitada, `rollout_percentage = 50` e um `subject` é informado
- **THEN** a resposta usa `RolloutIncluded` ou `RolloutExcluded` conforme o bucket determinístico e repetir a consulta retorna o mesmo resultado

#### Scenario: Rollout total sem subject
- **WHEN** a flag está habilitada com `rollout_percentage = 100` e nenhum `subject` é informado
- **THEN** a resposta é `enabled = true` com `reason = "RolloutIncluded"`

#### Scenario: Rollout intermediário sem subject
- **WHEN** a flag está habilitada com `0 < rollout_percentage < 100` e nenhum `subject` é informado
- **THEN** a resposta é `enabled = false` com `reason = "SubjectRequired"`

#### Scenario: Flag inexistente
- **WHEN** a avaliação é feita para uma combinação `environment`/`key` não cadastrada
- **THEN** a API responde 200 com `enabled = false` e `reason = "FlagNotFound"`

#### Scenario: Flag desabilitada ou arquivada
- **WHEN** a flag está `Archived` ou com `enabled = false`
- **THEN** a avaliação retorna `enabled = false` com `FlagArchived` ou `FlagDisabled`, respectivamente, mesmo com subject na allowlist

### Requirement: Cache de avaliação com invalidação
O sistema SHALL armazenar em cache a definição de flag usada na avaliação por um TTL configurável (`FLAGS_CACHE_TTL_SECONDS`, default 30 segundos; `0` desativa o cache) e MUST indicar o resultado no header `X-Cache: HIT|MISS`. Criação, atualização e arquivamento MUST invalidar a entrada de cache correspondente para que avaliações subsequentes no mesmo processo reflitam o novo estado imediatamente. Falhas de cache MUST NOT impedir a avaliação (tratar como miss).

#### Scenario: Primeira avaliação e reavaliação em cache
- **WHEN** a mesma flag é avaliada duas vezes dentro do TTL
- **THEN** a primeira resposta traz `X-Cache: MISS` e a segunda `X-Cache: HIT` com o mesmo resultado

#### Scenario: Invalidação após atualização
- **WHEN** a flag tem o toggle alterado e é avaliada novamente no mesmo processo
- **THEN** a avaliação traz `X-Cache: MISS` e reflete o estado atualizado

#### Scenario: Cache desativado
- **WHEN** `FLAGS_CACHE_TTL_SECONDS=0`
- **THEN** todas as avaliações trazem `X-Cache: MISS` e consultam o estado atual

### Requirement: Documentação e observabilidade de feature flags
Os endpoints do módulo SHALL aparecer no contrato OpenAPI consolidado em `/api-docs/openapi.json`/`/docs` com segurança Bearer e MUST ser observados pela telemetria transversal. O sistema MUST expor em `/metrics` os contadores Prometheus `feature_flag_evaluations_total` (rótulo `result` = `enabled`/`disabled`) e `feature_flags_changes_total` (rótulo `action` = `created`/`updated`/`archived`), além de spans de tracing com `key`, `environment` e/ou `subject` nas operações.

#### Scenario: Documentação inclui o módulo
- **WHEN** o documento OpenAPI é consultado
- **THEN** ele contém `/api/flags`, `/api/flags/{id}`, `/api/flags/{id}/archive`, `/api/flags/{id}/history` e `/api/flags/evaluate/{environment}/{key}` com `bearer_auth`

#### Scenario: Contadores após operações
- **WHEN** flags são criadas/atualizadas/arquivadas e avaliadas e `GET /metrics` é consultado
- **THEN** `feature_flag_evaluations_total` e `feature_flags_changes_total` refletem as operações realizadas

### Requirement: Superfície web admin de feature flags
O web admin SHALL oferecer `/flags` para listagem paginada com filtros de ambiente/status e formulário de criação de flag, e `/flags/{id}` para editar nome/descrição/toggle/rollout/allowlist, arquivar, visualizar o histórico de auditoria e simular a avaliação informando um `subject`. As rotas MUST exigir sessão autenticada e MUST exibir a lista completa de erros retornada pela API (RN-008).

#### Scenario: Criação pela web
- **WHEN** um `admin` autenticado preenche o formulário em `/flags` e envia
- **THEN** a página informa a flag criada e ela aparece na listagem

#### Scenario: Edição e simulação de avaliação
- **WHEN** o usuário abre `/flags/{id}`, altera o rollout e simula a avaliação com um `subject`
- **THEN** a página salva a alteração, atualiza o histórico e mostra `enabled` e `reason` retornados pela API

#### Scenario: Erro de negócio na web
- **WHEN** um `member` autenticado tenta criar ou editar uma flag pela web
- **THEN** a página exibe a mensagem de erro completa retornada pela API (403)
