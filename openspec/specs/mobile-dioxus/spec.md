# mobile-dioxus Specification

## Purpose

Disponibilizar o app mobile do Portfolio Hub em Dioxus para autenticação, perfil, portfólio de projetos e vitrine pública das ideias, consumindo o contrato HTTP da API com guards de sessão, tratamento completo de erros e build/testes executáveis sem toolchain nativa no fluxo de PR.

## Requirements

### Requirement: Fluxo de autenticação mobile
O app SHALL oferecer tela de login que envia `email` e `password` para `POST /api/auth/login`. Em sucesso (`200`), o app MUST armazenar token e dados do usuário na sessão em memória (incluindo `id`, `name`, `email` e `role`) e navegar para a Home autenticada. Em credenciais inválidas/erro de validação do backend (`401` com `{"errors":[...]}`), o app MUST permanecer no login, não invalidar sessão existente e exibir todas as mensagens retornadas; campos vazios SHOULD ser validados localmente antes do envio. O logout MUST estar acessível na tela de perfil/shell, limpar a sessão local e chamar `POST /api/auth/logout` em melhor esforço (aceitando `204` sem corpo), navegando para o login mesmo se a chamada falhar.

#### Scenario: Login com sucesso
- **WHEN** o usuário informa credenciais válidas e confirma o login
- **THEN** o app chama `POST /api/auth/login`, guarda token e usuário na sessão e apresenta a Home autenticada

#### Scenario: Login com credenciais inválidas
- **WHEN** a API responde `401` com `{"errors":["invalid credentials"]}`
- **THEN** o app permanece na tela de login, mantém o token ausente e exibe a lista completa de erros

#### Scenario: Logout
- **WHEN** o usuário aciona sair estando autenticado
- **THEN** o app limpa a sessão local e retorna à tela de login, mesmo que `POST /api/auth/logout` falhe ou retorne `204` sem corpo

#### Scenario: Sessão invalidada por 401 autenticado
- **WHEN** uma requisição autenticada (com Bearer token) recebe `401` da API
- **THEN** o app preserva as mensagens de erro, limpa a sessão local e redireciona para a tela de login

### Requirement: Perfil do usuário no mobile
O app SHALL oferecer tela de perfil autenticada que carrega `GET /api/me` e permite atualizar `name` e `email` via `PUT /api/me`. Enquanto a edição está em andamento, o app MUST indicar carregamento/desabilitação das ações; em sucesso, MUST refletir os dados atualizados na sessão e na tela; em falha, MUST exibir todas as mensagens de erro sem descartar os campos preenchidos. A tela MUST expor a ação de sair.

#### Scenario: Carregar perfil
- **WHEN** um usuário autenticado acessa a tela de perfil
- **THEN** o app consulta `GET /api/me` com Bearer token e exibe nome, e-mail e papel do usuário

#### Scenario: Atualizar perfil com sucesso
- **WHEN** o usuário altera nome/e-mail com dados válidos e salva
- **THEN** o app envia `PUT /api/me`, reflete os dados retornados na sessão e na tela

#### Scenario: Erro ao atualizar perfil
- **WHEN** a API responde `400` com múltiplas mensagens em `errors`
- **THEN** o app exibe todas as mensagens e mantém os valores digitados no formulário

### Requirement: Dashboard e portfólio de projetos no mobile
O app SHALL apresentar na Home autenticada o resumo de saúde do portfólio consultando `GET /api/health-dashboard` (`total_projects`, totais por `status`, por `team_id` e por `tech_id`). O app MUST permitir listar projetos com filtro por status e paginação via `GET /api/projects`, visualizar o detalhe por `GET /api/projects/{id}` e criar/editar projetos via `POST /api/projects` e `PUT /api/projects/{id}`. A listagem MUST indicar estado vazio e permitir navegar entre páginas; o formulário MUST validar localmente nome e `owner_id` obrigatórios e, quando o período for informado, `start <= end` com ambas as datas, sem substituir a validação do backend; erros da API MUST ser exibidos por completo. Projetos com status `Archived` MUST ser apresentados somente leitura, sem envio de edição. No envio, datas vazias MUST ser tratadas como ausência de valor (`null`), a `description` MUST ser preservada a partir do detalhe e o `status` MUST ser enviado apenas quando alterado; `team_ids`/`tech_ids` não são editados pelo mobile.

#### Scenario: Home com resumo de saúde
- **WHEN** um usuário autenticado entra na Home
- **THEN** o app consulta `GET /api/health-dashboard` com Bearer token e exibe total de projetos e totais por status/equipe/tecnologia

#### Scenario: Listagem paginada de projetos
- **WHEN** o usuário abre a lista de projetos e solicita a próxima página
- **THEN** o app consulta `GET /api/projects` com `page`/`per_page` (e `status` quando filtrado) e exibe os itens e a página atual

#### Scenario: Detalhe de projeto
- **WHEN** o usuário seleciona um projeto na lista
- **THEN** o app consulta `GET /api/projects/{id}` e exibe descrição, status, período, owner e vínculos retornados

#### Scenario: Criar projeto
- **WHEN** o usuário preenche o formulário com dados válidos e confirma
- **THEN** o app envia `POST /api/projects` e, em `201`, exibe o projeto criado

#### Scenario: Editar projeto
- **WHEN** o usuário altera dados de um projeto existente e salva
- **THEN** o app envia `PUT /api/projects/{id}` preservando `description` e status atual (salvo alteração explícita) e exibe o projeto atualizado

#### Scenario: Projeto arquivado somente leitura
- **WHEN** o usuário abre um projeto com status `Archived`
- **THEN** o app exibe os dados sem permitir salvar alterações

#### Scenario: Validação local impede envio inválido
- **WHEN** o usuário tenta salvar um projeto sem nome/owner ou com `end` anterior a `start`
- **THEN** o app não envia a requisição e exibe as mensagens de validação em lista

#### Scenario: Erro do backend no formulário
- **WHEN** a API responde `400`/`404` com `errors` ao salvar ou consultar um projeto
- **THEN** o app exibe todas as mensagens retornadas sem perder o contexto da tela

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

### Requirement: Navegação e guards de rota
O app SHALL usar rotas tipadas para login, Home, perfil, lista/detalhe/novo/edição de projeto e galeria/detalhe do Showcase, garantindo que `/projects/new` não seja capturada como id dinâmico. Rotas privadas (Home, perfil e projetos) MUST exigir sessão ativa e redirecionar para o login quando não autenticadas; a vitrine e o login MUST ser acessíveis sem sessão; usuário autenticado acessando o login MUST ser redirecionado para a Home. Os guards MUST reagir à mudança do estado de sessão (inclusive limpeza por `401`), e o app MUST oferecer navegação principal entre Portfólio, Showcase e Perfil quando autenticado. O token MUST residir apenas no estado/serviço de sessão, não sendo lido diretamente por telas.

#### Scenario: Rota privada sem sessão
- **WHEN** um usuário sem sessão acessa uma rota de projetos ou perfil
- **THEN** o app redireciona para a tela de login sem chamar a API autenticada

#### Scenario: Showcase acessível sem sessão
- **WHEN** um usuário sem sessão acessa a galeria ou o detalhe do Showcase
- **THEN** o app permite a navegação e consulta a API sem token

#### Scenario: Login com sessão ativa
- **WHEN** um usuário autenticado acessa a rota de login
- **THEN** o app redireciona para a Home

#### Scenario: Guard reage à invalidação de sessão
- **WHEN** a sessão é limpa após um `401` autenticado ou logout
- **THEN** o app redireciona para o login sem exigir remontagem manual da rota

#### Scenario: Navegação autenticada
- **WHEN** o usuário está autenticado
- **THEN** o app exibe a navegação principal e permite alternar entre Portfólio, Showcase e Perfil

### Requirement: Cliente HTTP e tratamento de erros
O app SHALL centralizar as chamadas HTTP em um cliente tipado configurável por `DUX_API_BASE_URL` (compile-time com fallback) e injetável em testes, injetando `Authorization: Bearer <token>` apenas em rotas autenticadas via provedor de token. O cliente MUST preservar a lista completa `{ "errors": [...] }` devolvida pela API (RN-008), inclusive em `401` (erros de login devem chegar à UI), MUST distinguir `401` de login (não invalida sessão) de `401` de chamada autenticada (invalida sessão), MUST fazer retry com backoff apenas em GET para `5xx`/timeout e MUST NOT repetir requisições `4xx`, MUST tratar respostas `204` sem corpo e MUST permitir atraso de retry injetável em testes. Todas as telas MUST exibir a lista completa de erros, nunca apenas a primeira mensagem.

#### Scenario: Erro de validação com múltiplas mensagens
- **WHEN** a API responde `400` com três mensagens em `errors`
- **THEN** o app exibe as três mensagens na UI na ordem recebida

#### Scenario: Login inválido preserva mensagens
- **WHEN** a API responde `401` com `{"errors":["invalid credentials"]}` no login
- **THEN** o cliente preserva a mensagem, não invalida sessão e a tela de login a exibe

#### Scenario: Falha transitória com retry
- **WHEN** um GET recebe `503` ou timeout
- **THEN** o cliente repete a chamada com backoff (até 2 tentativas) e, se a tentativa seguinte tiver sucesso, a tela apresenta os dados normalmente

#### Scenario: Erro de cliente sem retry
- **WHEN** a API responde `400`, `403` ou `404`
- **THEN** o cliente não repete a requisição e devolve os erros para a UI

#### Scenario: Logout sem corpo
- **WHEN** `POST /api/auth/logout` responde `204` sem corpo
- **THEN** o cliente conclui a chamada sem tentar interpretar JSON e a sessão local é limpa

#### Scenario: Base URL configurável
- **WHEN** o app é compilado com `DUX_API_BASE_URL` definido ou o cliente é construído com uma URL base injetada
- **THEN** todas as requisições usam essa URL base; sem a variável, usa o fallback compile-time documentado

### Requirement: Arquitetura por feature e domínio testável
O app SHALL separar cada bounded context (`identity`, `catalog`, `showcase`) em camadas de domínio, aplicação, infraestrutura e apresentação, mantendo domínio e aplicação livres de dependências de UI/framework/HTTP. Regras de negócio MUST permanecer no backend; o app MUST validar apenas invariantes de apresentação e mapear respostas da API para modelos de domínio compartilhados (`DomainResult`/`DomainErrors`). A apresentação MUST obter casos de uso/portas por composição central (sem instanciar adapters HTTP diretamente) e a sessão MUST ter um serviço de aplicação testável sem runtime de UI, com o estado reativo de apresentação apenas como wrapper. O CI MUST falhar se `domain`/`application` importarem Dioxus ou cliente HTTP.

#### Scenario: Domínio e aplicação independentes de Dioxus
- **WHEN** o código de domínio/aplicação é compilado e testado isoladamente
- **THEN** não há dependência de Dioxus, HTTP ou dispositivos nativos nessas camadas, e o check de fronteira no CI passa

#### Scenario: Erro de domínio na UI
- **WHEN** um caso de uso retorna `Err(DomainErrors)` com várias mensagens
- **THEN** a tela renderiza todos os itens da lista de erros

#### Scenario: Composição central de dependências
- **WHEN** uma tela precisa carregar/salvar dados ou acessar sessão
- **THEN** ela usa o caso de uso/serviço fornecido pela composição central, sem importar adapter HTTP concreto

### Requirement: Build, testes e pipeline móvel
O repositório SHALL compilar, formatar, lintar e testar o crate mobile no host sem exigir Android SDK/iOS toolchain. A cobertura de domínio + aplicação do mobile MUST ser ≥95% lines no CI, considerando apenas `domain` e `application` no gate (excluindo infraestrutura, apresentação, serviços/navegação/widgets/compartilhados e entrypoints). Testes E2E de contrato MUST cobrir login (sucesso e `401` com erros), invalidação de sessão em `401` autenticado, logout/`204`, listagem paginada/filtrada, detalhe/criação/edição de projeto, leitura pública do Showcase (galeria/filtros/detalhe/`400`/`404`) e retry `503→200` contra stub HTTP local; decisões de guard MUST ser cobertas em testes unitários/render. Builds nativos Android/iOS MUST ser opcionais (manual/tag) e MUST NOT exigir segredos de assinatura em pull requests.

#### Scenario: Validação no host
- **WHEN** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test -p mobile-dioxus` são executados no Linux sem toolchain móvel
- **THEN** os comandos concluem com sucesso usando as features padrão do crate

#### Scenario: Gate de cobertura mobile
- **WHEN** o CI executa o gate de cobertura de `mobile-dioxus`
- **THEN** o comando falha se a cobertura de linhas de domínio + aplicação ficar abaixo de 95%, sem incluir arquivos de infraestrutura/apresentação no cálculo

#### Scenario: CI de PR sem segredos de assinatura
- **WHEN** um pull request é aberto
- **THEN** o pipeline executa lint/testes/cobertura/E2E de contrato e o check de fronteira sem acionar build nativo assinado nem exigir keystores/certificados
