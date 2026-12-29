# showcase Specification

## Purpose
Disponibilizar a vitrine pública das 24 entradas do portfólio (20 ideias + trilha Modernização Protheus) — com seed idempotente, status/release/trilha, link de demo, README ("por que esta arquitetura?"), vínculo a projetos do Catalog e navegação pública — mantendo a edição restrita a usuários autenticados.

## Requirements

### Requirement: Seed idempotente das entradas do Showcase
O sistema SHALL popular as entradas da vitrine a partir de um dataset versionado com 24 entradas: as 20 ideias originais (`idea_number` 1..20, trilha `Portfolio`) e as 4 entradas da trilha Modernização Protheus (`idea_number` 21..24, trilha `Protheus`). O `idea_number` MUST ser único no intervalo 1..=24. A execução do seed MUST ser idempotente: reexecutar MUST atualizar/inserir por `idea_number` sem duplicar entradas e MUST preservar o estado (identificador, status e conteúdo) das entradas já existentes.

#### Scenario: Seed executado duas vezes
- **WHEN** o seed é executado novamente com o mesmo dataset
- **THEN** o total permanece 24, nenhuma entrada é duplicada e o estado das entradas existentes é preservado

#### Scenario: Dataset inválido
- **WHEN** o dataset contém `idea_number` duplicado, fora de `1..=24` ou quantidade diferente de 24 entradas
- **THEN** o seed rejeita o dataset com a lista completa de erros

#### Scenario: Seed inicial cria a trilha Protheus
- **WHEN** o seed é executado em uma base que só possui as 20 ideias originais
- **THEN** as entradas 21..24 são criadas com trilha `Protheus` e as entradas 1..20 permanecem inalteradas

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
O sistema SHALL expor, sem autenticação, a listagem das entradas (com filtro por release, status e trilha, e paginação) e o detalhe por `idea_number` (`1..=24`). Cards e detalhe MUST expor a trilha (`track`).

#### Scenario: Listar sem token
- **WHEN** `GET /api/showcase` é chamado sem token
- **THEN** a API responde 200 com as entradas paginadas e a trilha de cada uma

#### Scenario: Filtrar por release
- **WHEN** a listagem é solicitada com `release=MVP`
- **THEN** retorna apenas entradas da release informada

#### Scenario: Filtrar por trilha
- **WHEN** a listagem é solicitada com `track=Protheus`
- **THEN** retorna apenas as entradas `21..=24` da trilha Protheus; `track=Portfolio` retorna apenas `1..=20`

#### Scenario: Trilha inválida na listagem
- **WHEN** a listagem é solicitada com `track=unknown`
- **THEN** a API responde 400 com a lista de erros em `{ "errors": [...] }`

#### Scenario: Detalhe por idea
- **WHEN** `GET /api/showcase/{idea}` é solicitado para uma ideia existente entre 1 e 24
- **THEN** a API retorna o detalhe com README, demo link e trilha

### Requirement: Autorização da edição do Showcase
A edição (`PUT /api/showcase/{idea}`) SHALL exigir Bearer JWT válido (`AuthUser`); usuários autenticados (`admin` ou `member`) MAY editar. Requisições sem token MUST retornar 401.

#### Scenario: Editar sem token
- **WHEN** `PUT /api/showcase/{idea}` é chamado sem `Authorization`
- **THEN** a API responde 401 e não aplica a edição

### Requirement: Contrato REST e formato de erro
Os endpoints do Showcase SHALL expor `GET /api/showcase`, `GET /api/showcase/{idea}` e `PUT /api/showcase/{idea}` com status HTTP adequados (200 em leitura/edição, 400 em validação, 401 sem autenticação, 404 em entrada inexistente) e, em falha de validação, corpo `{ "errors": [...] }` com a lista completa (RN-008). O parâmetro `idea` MUST aceitar o intervalo `1..=24` e o contrato de leitura MUST incluir `track`.

#### Scenario: Entrada inexistente
- **WHEN** a edição ou leitura referencia uma `idea` válida na faixa mas inexistente
- **THEN** a API responde 404

#### Scenario: Idea fora da faixa
- **WHEN** `GET /api/showcase/25` ou `GET /api/showcase/0` é solicitado
- **THEN** a API responde 400 com `{ "errors": [...] }`

#### Scenario: Erro de validação acumulado
- **WHEN** a edição envia status inválido, demo link inválido e project_ref inválido
- **THEN** a API responde 400 com as três mensagens em `errors`

### Requirement: Web Showcase
O web admin SHALL oferecer `/showcase` (galeria pública das 24 entradas com filtro por release, status e trilha), `/showcase/{idea}` (detalhe público com README, demo e trilha, `1..=24`) e `/showcase/{idea}/edit` (edição protegida), preservando `{ "errors": [...] }` na UI.

#### Scenario: Galeria pública
- **WHEN** um visitante acessa `/showcase` sem sessão
- **THEN** a galeria das 24 ideias é exibida com filtro de trilha

#### Scenario: Filtrar galeria por trilha
- **WHEN** o visitante seleciona a trilha Protheus na galeria
- **THEN** apenas as entradas 21..24 são exibidas

#### Scenario: Edição protegida
- **WHEN** um visitante sem sessão acessa `/showcase/{idea}/edit`
- **THEN** é redirecionado para `/login`

### Requirement: Trilha das entradas do Showcase
O sistema SHALL classificar cada entrada da vitrine em uma trilha (`Portfolio` ou `Protheus`). As entradas `1..=20` MUST pertencer a `Portfolio` e as entradas `21..=24` MUST pertencer a `Protheus`. A trilha MUST ser definida na criação/seed e MUST NOT ser alterada por edição (`PUT /api/showcase/{idea}`). A leitura (lista e detalhe) SHALL expor a trilha.

#### Scenario: Seed distribui as entradas por trilha
- **WHEN** o seed é executado com o dataset versionado
- **THEN** as entradas 1..20 ficam com trilha `Portfolio` e as entradas 21..24 ficam com trilha `Protheus`

#### Scenario: Edição preserva a trilha
- **WHEN** uma entrada é editada via `PUT /api/showcase/{idea}` com status, demo link ou README
- **THEN** a trilha permanece a mesma definida no seed, mesmo que o payload tente informar `track`

#### Scenario: Dataset com trilha incoerente
- **WHEN** o dataset informa uma entrada `1..=20` com trilha `Protheus` ou uma entrada `21..=24` com trilha `Portfolio`
- **THEN** o seed rejeita o dataset com a lista completa de erros
