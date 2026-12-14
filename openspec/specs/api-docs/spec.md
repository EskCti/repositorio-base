# api-docs Specification

## Purpose
Disponibilizar o contrato OpenAPI consolidado da API do Portfolio Hub e uma interface pública de documentação em `/docs`, cobrindo Identity, Catalog e Showcase.

## Requirements

### Requirement: Contrato OpenAPI consolidado
O sistema SHALL expor publicamente `GET /api-docs/openapi.json` com status 200 e um documento OpenAPI 3 válido contendo os endpoints e schemas de Identity, Catalog e Showcase. O documento MUST declarar o esquema de segurança Bearer JWT com claims `sub/role/exp`.

#### Scenario: JSON OpenAPI acessível sem token
- **WHEN** `GET /api-docs/openapi.json` é chamado sem autenticação
- **THEN** a API responde 200 com JSON OpenAPI contendo `/api/auth/login`, `/api/projects`, `/api/teams`, `/api/projects/{id}`, `/api/showcase` e `/api/showcase/{idea}`

#### Scenario: Segurança Bearer documentada
- **WHEN** o documento OpenAPI é inspecionado
- **THEN** o esquema `bearer_auth` (HTTP bearer/JWT) está presente em `components.securitySchemes` e as rotas protegidas o referenciam

### Requirement: Swagger UI pública em `/docs`
O sistema SHALL servir uma Swagger UI pública em `GET /docs` com status 200, apontando para o JSON OpenAPI consolidado.

#### Scenario: Acesso à documentação sem token
- **WHEN** `GET /docs` é chamado sem autenticação
- **THEN** a API responde 200 com HTML da Swagger UI referenciando `/api-docs/openapi.json`

#### Scenario: Documentação não exige sessão
- **WHEN** um usuário anônimo acessa `/docs` ou `/api-docs/openapi.json`
- **THEN** nenhuma credencial é solicitada e nenhum redirect para `/login` ocorre
