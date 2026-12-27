## ADDED Requirements

### Requirement: Detalhe de projeto por ID
O sistema SHALL expor `GET /api/projects/{id}` autenticado por Bearer JWT (`AuthUser`), retornando `200` com o projeto no formato `ProjectOutDTO` (`id`, `name`, `description`, `status`, `start`, `end`, `owner_id`, `archived_at`, `team_ids`, `tech_ids`) quando existir, `404` com corpo `{ "errors": [...] }` quando o projeto não existir e `401` sem token válido. O endpoint MUST ser publicado no contrato OpenAPI (`/docs` e `/api-docs/openapi.json`).

#### Scenario: Consultar projeto existente
- **WHEN** `GET /api/projects/{id}` é chamado com token válido para um projeto existente
- **THEN** a API responde `200` com `id`, `name`, `description`, `status`, período, `owner_id`, `archived_at`, `team_ids` e `tech_ids` do projeto

#### Scenario: Projeto inexistente
- **WHEN** `GET /api/projects/{id}` é chamado com token válido para um id inexistente
- **THEN** a API responde `404` com corpo `{ "errors": [...] }`

#### Scenario: Consultar projeto sem token
- **WHEN** `GET /api/projects/{id}` é chamado sem `Authorization: Bearer <token>`
- **THEN** a API responde `401` e não retorna dados do projeto

## MODIFIED Requirements

### Requirement: Contrato REST e formato de erro
Os endpoints de Catalog SHALL expor `/api/projects`, `/api/projects/{id}` (leitura e edição), `/api/teams`, `/api/technologies` e `/api/health-dashboard` com status HTTP adequados (201 na criação, 200 em leituras/edições, 204 em remoções de vínculo, 400 em erro de validação, 401 sem autenticação, 404 em recurso inexistente) e, em falha de validação, corpo `{ "errors": [...] }`.

#### Scenario: Erro de validação em JSON
- **WHEN** uma criação viola regras de domínio
- **THEN** a API responde com status de erro e corpo `{ "errors": [...] }`

#### Scenario: Leitura de projeto inexistente
- **WHEN** `GET /api/projects/{id}` é chamado para um projeto que não existe
- **THEN** a API responde `404` com corpo `{ "errors": [...] }`
