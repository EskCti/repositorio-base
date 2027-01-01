## ADDED Requirements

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
