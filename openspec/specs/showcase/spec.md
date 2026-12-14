# showcase Specification

## Purpose
Disponibilizar a vitrine pública das 20 ideias do portfólio — com seed idempotente, status/release, link de demo, README ("por que esta arquitetura?"), vínculo a projetos do Catalog e navegação pública — mantendo a edição restrita a usuários autenticados.

## Requirements

### Requirement: Seed idempotente das 20 ideias
O sistema SHALL popular as 20 ideias a partir de um dataset versionado, com `idea_number` único no intervalo 1..20. A execução do seed MUST ser idempotente: reexecutar MUST atualizar/inserir por `idea_number` sem duplicar entradas.

#### Scenario: Seed executado duas vezes
- **WHEN** o seed é executado novamente com o mesmo dataset
- **THEN** o total permanece 20 e nenhuma entrada é duplicada

#### Scenario: Dataset inválido
- **WHEN** o dataset contém `idea_number` duplicado ou fora de 1..20
- **THEN** o seed rejeita o dataset com a lista de erros

### Requirement: Ciclo de vida e publicação da entrada
O sistema SHALL permitir criar, atualizar conteúdo e alterar o status (`Planned`, `InProgress`, `Done`). A transição para `Done` (`publish`) MUST exigir README não vazio e link de demonstração válido (DEC-014).

#### Scenario: Publicar sem README/link
- **WHEN** uma entrada é publicada sem README ou sem demo link
- **THEN** o sistema rejeita a publicação com erro de domínio

#### Scenario: Publicar com README e link
- **WHEN** a entrada possui README e demo link válidos e é publicada
- **THEN** o status passa para `Done`

### Requirement: Vínculo a projeto válido
O sistema SHALL permitir vincular/desvincular uma entrada a um projeto do Catalog via `project_ref` opcional. Quando informado, o `project_ref` MUST referenciar um projeto existente, validado por `ProjectLookupPort`.

#### Scenario: Vincular projeto inexistente
- **WHEN** a edição informa um `project_ref` que não existe no Catalog
- **THEN** o sistema rejeita com erro indicando projeto inválido

### Requirement: Edição de entrada do Showcase
O sistema SHALL permitir editar status, demo link, README e `project_ref` de uma entrada existente, retornando a lista completa de erros quando a entrada violar invariantes.

#### Scenario: Editar entrada existente
- **WHEN** uma edição válida é aplicada a uma entrada existente
- **THEN** o sistema persiste as mudanças e retorna a entrada atualizada

### Requirement: Leitura pública do Showcase
O sistema SHALL expor, sem autenticação, a listagem das entradas (com filtro por release/status e paginação) e o detalhe por `idea_number`.

#### Scenario: Listar sem token
- **WHEN** `GET /api/showcase` é chamado sem token
- **THEN** a API responde 200 com as entradas paginadas

#### Scenario: Filtrar por release
- **WHEN** a listagem é solicitada com `release=MVP`
- **THEN** retorna apenas entradas da release informada

#### Scenario: Detalhe por idea
- **WHEN** `GET /api/showcase/{idea}` é solicitado para uma ideia existente
- **THEN** a API retorna o detalhe com README e demo link

### Requirement: Autorização da edição do Showcase
A edição (`PUT /api/showcase/{idea}`) SHALL exigir Bearer JWT válido (`AuthUser`); usuários autenticados (`admin` ou `member`) MAY editar. Requisições sem token MUST retornar 401.

#### Scenario: Editar sem token
- **WHEN** `PUT /api/showcase/{idea}` é chamado sem `Authorization`
- **THEN** a API responde 401 e não aplica a edição

### Requirement: Contrato REST e formato de erro
Os endpoints do Showcase SHALL expor `GET /api/showcase`, `GET /api/showcase/{idea}` e `PUT /api/showcase/{idea}` com status HTTP adequados (200 em leitura/edição, 400 em validação, 401 sem autenticação, 404 em entrada inexistente) e, em falha de validação, corpo `{ "errors": [...] }`.

#### Scenario: Entrada inexistente
- **WHEN** a edição referencia uma `idea` inexistente
- **THEN** a API responde 404

### Requirement: Web Showcase
O web admin SHALL oferecer `/showcase` (galeria pública), `/showcase/{idea}` (detalhe público com README e demo) e `/showcase/{idea}/edit` (edição protegida), preservando `{ "errors": [...] }` na UI.

#### Scenario: Galeria pública
- **WHEN** um visitante acessa `/showcase` sem sessão
- **THEN** a galeria das ideias é exibida

#### Scenario: Edição protegida
- **WHEN** um visitante sem sessão acessa `/showcase/{idea}/edit`
- **THEN** é redirecionado para `/login`
