# catalog Specification

## Purpose
Permitir que a equipe cadastre e mantenha o portfólio de projetos, equipes e tecnologias, refletindo o ciclo de vida dos projetos, organizando pessoas, vinculando equipes/tecnologias e medindo a saúde do portfólio, com contratos REST estáveis consumidos pelo web admin.

## Requirements

### Requirement: Ciclo de vida e arquivamento de projeto
O sistema SHALL permitir criar, renomear, alterar descrição, alterar status e arquivar um projeto. As transições de status MUST ser apenas para frente (`Planned → InProgress → Completed|Cancelled → Archived`), com `Archived` terminal. O arquivamento MUST ser permitido somente quando o status for `Completed` ou `Cancelled` (RN-001/DEC-011).

#### Scenario: Arquivar projeto concluído
- **WHEN** um projeto `Completed` é arquivado
- **THEN** o sistema grava `archived_at` e passa o status para `Archived`

#### Scenario: Bloquear arquivamento prematuro
- **WHEN** um projeto `InProgress` tenta ser arquivado
- **THEN** o sistema rejeita a operação e retorna a lista completa de erros de domínio

#### Scenario: Bloquear transição regressiva
- **WHEN** um projeto `Completed` tenta voltar para `InProgress`
- **THEN** o sistema rejeita a transição e retorna erro de domínio

### Requirement: Owner válido no cadastro de projeto
Ao criar um projeto, o sistema SHALL validar que o `owner_id` referencia um usuário existente no Identity, de forma síncrona (RN-002/DEC-013). Se o owner não existir, a criação MUST falhar com a lista completa de erros.

#### Scenario: Criar projeto com owner inexistente
- **WHEN** a criação referencia um `owner_id` que não existe em Identity
- **THEN** o sistema não persiste o projeto e retorna erro indicando owner inválido

#### Scenario: Criar projeto com owner válido
- **WHEN** a criação referencia um `owner_id` existente
- **THEN** o projeto é persistido com status `Planned`

### Requirement: Período válido de projeto
O sistema SHALL validar que, quando um período for informado, a data de início seja menor ou igual à data de fim (RN-003). Períodos inválidos MUST ser rejeitados com erro de domínio.

#### Scenario: Período com início após o fim
- **WHEN** um projeto é criado com `start` posterior a `end`
- **THEN** o sistema rejeita e retorna erro de período inválido

### Requirement: Unicidade de membro por e-mail na equipe
O sistema SHALL manter `Member` como entidade interna da `Team` e garantir que o e-mail seja único por equipe (normalizado em minúsculas). A mesma pessoa (mesmo e-mail) MUST poder participar de equipes diferentes (RN-004/DEC-012).

#### Scenario: Adicionar membro duplicado na mesma equipe
- **WHEN** um membro com e-mail já existente (após normalização) é adicionado à mesma equipe
- **THEN** o sistema rejeita e retorna erro de duplicidade

#### Scenario: Adicionar mesma pessoa em outra equipe
- **WHEN** um e-mail já presente na equipe A é adicionado à equipe B
- **THEN** o sistema aceita o membro na equipe B

### Requirement: Catálogo global de tecnologias com tag normalizada
O sistema SHALL normalizar `TechTag` (trim, minúsculas, colapso de espaços, 1..40 caracteres) e manter unicidade global do catálogo (RN-005/DEC-016). Tags duplicadas após normalização MUST ser rejeitadas.

#### Scenario: Rejeitar tag duplicada por normalização
- **WHEN** uma tecnologia é criada com tag equivalente a uma existente após normalização (ex.: `Rust` vs `  rust `)
- **THEN** o sistema rejeita a criação com erro de duplicidade global

### Requirement: Vínculos N:N idempotentes projeto↔equipe/tecnologia
O sistema SHALL vincular e desvincular projetos a equipes e a tecnologias por ID, de forma idempotente: vincular duas vezes não MUST duplicar e desvincular remove o vínculo existente.

#### Scenario: Vincular equipe duas vezes
- **WHEN** a mesma equipe é vinculada duas vezes ao mesmo projeto
- **THEN** o projeto mantém um único vínculo com essa equipe

#### Scenario: Desvincular equipe
- **WHEN** uma equipe vinculada é desvinculada do projeto
- **THEN** o vínculo é removido

### Requirement: Listagem, filtro e paginação de projetos
O sistema SHALL listar projetos com filtros por status, equipe e tecnologia, com paginação e ordenação estável (RF-007). A listagem MUST retornar metadados de paginação e respeitar os filtros informados.

#### Scenario: Filtrar por status e paginar
- **WHEN** a listagem é solicitada com `status` e `page`
- **THEN** o sistema retorna apenas projetos no status informado, paginados e ordenados de forma estável

### Requirement: Dashboard de saúde do portfólio
O sistema SHALL fornecer totais agregados de projetos por status, por equipe e por tecnologia (RF-008). O resultado MUST ser correto quando não houver dados (totais zerados). O dashboard MUST considerar todos os projetos, inclusive `Archived`, e o status `Archived` MUST aparecer no balde de `by_status`.

#### Scenario: Dashboard sem dados
- **WHEN** não há projetos cadastrados
- **THEN** o dashboard retorna totais zerados

#### Scenario: Dashboard com dados
- **WHEN** existem projetos em diferentes status/equipes/tecnologias
- **THEN** o dashboard retorna os totais agregados correspondentes

#### Scenario: Projeto arquivado contabilizado
- **WHEN** existe um projeto `Archived`
- **THEN** ele é contabilizado no total e no balde `Archived` de `by_status`

### Requirement: Acúmulo de erros de domínio
Falhas de validação de domínio MUST ser acumuladas e retornadas como a lista completa de erros por requisição (RN-008), nunca apenas o primeiro erro.

#### Scenario: Múltiplas violações de entrada
- **WHEN** um projeto é criado com nome vazio e período inválido
- **THEN** a resposta contém ambos os erros na lista

### Requirement: Autenticação e autorização dos endpoints de Catalog
Todos os endpoints de Catalog SHALL exigir Bearer JWT válido (extractor `AuthUser`); requisições sem token válido MUST retornar `401`. Usuários autenticados com papel `admin` ou `member` MUST poder criar, editar, arquivar e vincular (RF-011); não há escopo por dono individual no MVP.

#### Scenario: Requisição sem token
- **WHEN** um endpoint de Catalog é chamado sem `Authorization: Bearer <token>`
- **THEN** a API responde `401` e não executa a operação

#### Scenario: Member autenticado escreve
- **WHEN** um usuário com papel `member` cria um projeto com token válido
- **THEN** a operação é permitida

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

### Requirement: Contrato REST e formato de erro
Os endpoints de Catalog SHALL expor `/api/projects`, `/api/projects/{id}` (leitura e edição), `/api/teams`, `/api/technologies` e `/api/health-dashboard` com status HTTP adequados (201 na criação, 200 em leituras/edições, 204 em remoções de vínculo, 400 em erro de validação, 401 sem autenticação, 404 em recurso inexistente) e, em falha de validação, corpo `{ "errors": [...] }`.

#### Scenario: Erro de validação em JSON
- **WHEN** uma criação viola regras de domínio
- **THEN** a API responde com status de erro e corpo `{ "errors": [...] }`

#### Scenario: Leitura de projeto inexistente
- **WHEN** `GET /api/projects/{id}` é chamado para um projeto que não existe
- **THEN** a API responde `404` com corpo `{ "errors": [...] }`
