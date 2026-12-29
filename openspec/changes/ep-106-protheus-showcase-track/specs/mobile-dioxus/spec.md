## MODIFIED Requirements

### Requirement: Vitrine pública do Showcase no mobile
O app SHALL oferecer galeria e detalhe das ideias sem exigir autenticação, acessíveis inclusive a partir da tela de login. A galeria MUST consultar `GET /api/showcase` com filtros opcionais de `release` (`Mvp`, `R1`..`R4`) e `status` (`Planned`, `InProgress`, `Done`) e paginação; o detalhe MUST validar `idea` em `1..=24` e consultar `GET /api/showcase/{idea}` para exibir título, resumo, status, release, trilha, README e link de demonstração quando existir. O app MUST tratar entrada inválida (`400`), inexistente (`404`) e filtros inválidos (`400`) exibindo a lista completa de erros sem derrubar a navegação, oferecendo retorno à galeria.

#### Scenario: Galeria pública sem token
- **WHEN** um usuário sem sessão abre a vitrine
- **THEN** o app consulta `GET /api/showcase` sem `Authorization` e exibe os cards paginados, incluindo as entradas da trilha Protheus

#### Scenario: Acesso à vitrine a partir do login
- **WHEN** um usuário sem sessão está na tela de login
- **THEN** o app oferece navegação para a galeria pública do Showcase

#### Scenario: Filtrar vitrine
- **WHEN** o usuário seleciona release e/ou status na galeria
- **THEN** o app envia os valores aceitos pela API em `GET /api/showcase` e exibe apenas os itens correspondentes

#### Scenario: Detalhe da ideia
- **WHEN** o usuário seleciona um card da vitrine
- **THEN** o app consulta `GET /api/showcase/{idea}` e exibe o README e o link de demonstração, quando houver

#### Scenario: Detalhe da ideia da trilha
- **WHEN** o usuário seleciona um card da trilha Protheus (`21..24`)
- **THEN** o app consulta `GET /api/showcase/{idea}` e exibe o detalhe com a trilha, o README e o link de demonstração, quando houver

#### Scenario: Ideia inválida ou inexistente
- **WHEN** o detalhe é solicitado para uma ideia fora de `1..=24`, não numérica ou inexistente
- **THEN** o app exibe a lista de erros correspondente e mantém uma ação de retorno à galeria
