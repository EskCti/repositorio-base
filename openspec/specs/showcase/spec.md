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

### Requirement: Galeria de mídias e conteúdo detalhado da entrada
O sistema SHALL permitir que cada entrada do Showcase possua uma galeria ordenada de 0 até o limite configurado (default 8) de mídias, cada uma classificada como foto ou vídeo curto, com URL de mídia, texto alternativo obrigatório, legenda opcional e miniatura/pôster obrigatório para vídeos. A entrada SHALL possuir também uma descrição detalhada em Markdown (opcional). URLs de mídia MUST aceitar `https` ou caminho estático absoluto iniciado por `/` (sem `//` nem traversal `..`). A leitura pública de cards MUST expor a mídia de capa (primeira foto ou pôster do primeiro vídeo) e a contagem de mídias; a leitura de detalhe MUST expor todas as mídias ordenadas e a descrição detalhada.

#### Scenario: Salvar entrada com mídias válidas
- **WHEN** uma edição informa fotos e vídeos válidos, ordenados, com texto alternativo e pôster para vídeos
- **THEN** as mídias são persistidas na ordem informada e o detalhe público as retorna nessa ordem

#### Scenario: Mídias inválidas com erros acumulados
- **WHEN** a edição envia uma foto sem texto alternativo, um vídeo sem pôster e uma URL inválida
- **THEN** a API responde 400 com as três mensagens em `{ "errors": [...] }` e não persiste a edição

#### Scenario: Limite de mídias excedido
- **WHEN** a edição envia mais mídias do que o limite configurado
- **THEN** a API rejeita com erro de domínio listando o limite e não persiste a edição

#### Scenario: Campos omitidos e limpeza
- **WHEN** a edição omite o campo de mídias
- **THEN** a galeria atual é preservada; quando envia lista vazia, a galeria é limpa

#### Scenario: Card com mídia de capa
- **WHEN** a listagem pública retorna uma entrada com mídias
- **THEN** o card expõe a URL da mídia de capa e a contagem de mídias; entradas sem mídia retornam capa ausente e contagem zero

### Requirement: Links de demo e repositório confiáveis
O sistema SHALL permitir configurar, por entrada, um link de demonstração (`demo_link`) com rótulo opcional (`demo_link_label`), um link de repositório (`repo_link`, ex.: GitHub) e manter a descrição detalhada. Links MUST ser URLs `http`/`https` válidas; rótulo de demo MUST ter 1..=120 caracteres quando informado. A leitura pública (cards e detalhe) MUST expor esses campos. A interface MUST NOT renderizar link de demo nem de repositório quando o campo correspondente estiver ausente; quando o demo existir sem rótulo, o texto do link MUST ser o título da entrada. O link de repositório MUST ser exibido como GitHub quando apontar para `github.com`.

#### Scenario: Entrada com demo e repositório
- **WHEN** a entrada possui `demo_link`, `demo_link_label` e `repo_link` válidos
- **THEN** o detalhe e o modal exibem o link de demo com o rótulo informado e o link do GitHub

#### Scenario: Entrada sem demo
- **WHEN** a entrada não possui `demo_link`
- **THEN** a interface não exibe link de demo quebrado, exibindo indicação de demo indisponível

#### Scenario: Link de repositório inválido
- **WHEN** a edição envia um `repo_link` que não é URL válida
- **THEN** a API responde 400 com a mensagem no campo correspondente em `{ "errors": [...] }`

#### Scenario: Limpar link opcional
- **WHEN** a edição envia `demo_link` ou `repo_link` vazio
- **THEN** o respectivo link é removido da entrada

### Requirement: Modal imersivo da entrada na galeria
O sistema SHALL abrir, ao clicar em um card da galeria `/showcase`, um modal acessível com carrossel de fotos e vídeos curtos da entrada, descrição detalhada do sistema, links de demo e repositório e acesso à página completa `/showcase/{idea}`. O modal MUST suportar navegação por teclado (setas para mídias, `Esc` para fechar), foco preso enquanto aberto com retorno de foco ao card de origem, fechamento por fundo e URL compartilhável com o estado aberto (`/showcase?quadro={idea}`), de modo que recarregar a página ou usar o histórico reabra/fechar o modal correspondente. Entradas sem mídias MUST exibir fallback visual sem quebrar o layout.

#### Scenario: Abrir modal pelo card
- **WHEN** um visitante clica em um card da galeria
- **THEN** o modal abre com a mídia inicial, a descrição detalhada e os links disponíveis, e a URL passa a conter `quadro={idea}`

#### Scenario: Navegar mídias e fechar
- **WHEN** o modal está aberto e o visitante usa as setas para percorrer mídias e pressiona `Esc`
- **THEN** o carrossel avança/retrocede entre fotos e vídeos e o modal fecha, devolvendo o foco ao card de origem

#### Scenario: Deep link do modal
- **WHEN** a página `/showcase?quadro=7` é carregada diretamente
- **THEN** o modal da entrada 7 é aberto sobre a galeria

#### Scenario: Entrada sem mídias
- **WHEN** o modal de uma entrada sem mídias é aberto
- **THEN** um estado visual de fallback é exibido com a descrição detalhada e os links disponíveis

### Requirement: Hover preview de links com site e GitHub
O sistema SHALL exibir, ao passar o ponteiro ou focar um link de demo, um quadro flutuante (hover preview) com mídia do site (foto ou vídeo curto), link do site e link do GitHub quando configurados. O quadro MUST abrir após intenção de hover sem deslocar o layout, MUST permanecer aberto enquanto o ponteiro estiver sobre o link ou sobre o próprio quadro, e MUST fechar quando o ponteiro sair de ambos (com tolerância para o trajeto) ou com `Esc`. Em dispositivos de toque, um toque MUST abrir o quadro e outro toque fora fechá-lo. Em foco por teclado, o quadro MUST abrir e fechar com `Esc`, mantendo navegação acessível ao conteúdo. Vídeos do preview MUST iniciar sem som, em loop e apenas quando o preview estiver aberto, pausando ao fechar.

#### Scenario: Hover abre e permanece ao entrar no quadro
- **WHEN** o ponteiro entra no link de demo e depois se move para dentro do quadro flutuante
- **THEN** o quadro abre com mídia e links e permanece aberto enquanto o ponteiro está no quadro

#### Scenario: Sair fecha o quadro
- **WHEN** o ponteiro sai do link e do quadro flutuante
- **THEN** o quadro fecha após a tolerância de saída

#### Scenario: Foco por teclado
- **WHEN** o visitante navega por teclado até o link de demo
- **THEN** o quadro abre com os links acessíveis e fecha com `Esc`

#### Scenario: Sem link de demo configurado
- **WHEN** a entrada não possui `demo_link`
- **THEN** não existe link com hover preview e nenhuma URL inexistente é exibida

### Requirement: Experiência visual moderna, acessível e performática
A galeria, os cards, o modal e o hover preview SHALL adotar experiência moderna com micro-interações (tilt/spotlight no card, carrossel com arraste/inércia, transições suaves, filtros animados), respeitando `prefers-reduced-motion` (desabilitando tilt, parallax, autoplay e animações não essenciais). A interface MUST atender WCAG 2.2 AA: textos alternativos das mídias, foco visível, contraste adequado, navegação completa por teclado e papéis ARIA do modal. Mídias MUST ser carregadas de forma lazy fora do modal/primeira dobra; vídeos MUST usar reprodução embutida sem som e MUST ser pausados ao fechar o modal/preview ou sair da viewport.

#### Scenario: Preferência por movimento reduzido
- **WHEN** o sistema operacional do visitante está configurado com `prefers-reduced-motion`
- **THEN** tilt, parallax, autoplay e animações não essenciais são desabilitados, mantendo o conteúdo acessível

#### Scenario: Vídeo no modal
- **WHEN** uma mídia de vídeo é exibida no modal
- **THEN** o vídeo reproduz sem som, em loop e pausa quando o modal é fechado

#### Scenario: Acessibilidade do modal
- **WHEN** o modal está aberto
- **THEN** possui papel de diálogo modal, rótulo acessível, foco preso e todos os controles alcançáveis por teclado

### Requirement: Edição administrativa de mídias, descrição e links
O sistema SHALL permitir, na edição protegida `/showcase/{idea}/edit`, cadastrar, remover e reordenar mídias, editar a descrição detalhada, o link de repositório e o rótulo do link de demo, com pré-visualização e exibição da lista completa de erros. A edição MUST continuar exigindo Bearer JWT válido; requisições sem autenticação MUST retornar 401 sem alterar a entrada. Campos omitidos preservam o valor atual e campos opcionais vazios limpam o valor. A persistência MUST ser atômica por edição (falha de validação não persiste parcialmente).

#### Scenario: Editar mídias e links com sucesso
- **WHEN** um usuário autenticado adiciona duas mídias, reordena, define descrição detalhada e `repo_link` válidos e salva
- **THEN** a edição é persistida e refletida no detalhe público e no modal

#### Scenario: Editar sem autenticação
- **WHEN** `PUT /api/showcase/{idea}` é chamado sem token válido
- **THEN** a API responde 401 e a entrada permanece inalterada

#### Scenario: Erros completos na edição web
- **WHEN** o formulário envia múltiplos campos inválidos
- **THEN** a UI exibe a lista completa de erros retornada pela API e mantém a entrada anterior intacta

#### Scenario: Entrada inexistente
- **WHEN** a edição referencia uma `idea` válida na faixa, mas inexistente
- **THEN** a API responde 404 com `{ "errors": [...] }`
