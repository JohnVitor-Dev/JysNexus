# Notas — 06-creating-depth.md

> Fonte: refactoring-ui-md/capitulos/06-creating-depth.md

## Regras

### Regra 1 — Emular uma luz vinda de cima
- **Regra:** Para um elemento parecer elevado ou embutido, imite uma fonte de luz acima: borda superior mais clara e sombra inferior para o que se eleva; borda inferior mais clara e sombra superior para o que se afunda.
- **Quando usar:** Em botões, cards, inputs, checkboxes e "poços" que precisam comunicar relevo ou recesso.
- **Quando não usar:** Quando não há intenção de sugerir volume (telas planas puras); não exagere buscando realismo fotorrealista, que deixa a interface poluída.
- **Exemplo certo:** Botão elevado com filete superior levemente mais claro e sombra escura pequena logo abaixo; input com sombra interna escura no topo e borda inferior mais clara.
- **Exemplo errado:** Sombra escura acima de um botão que deveria parecer elevado, ou borda superior escura em um input que deveria parecer escavado.
- **Fonte:** 06-creating-depth.md, seção "Emulate a light source" (pp. 172–179, PDF).

### Regra 2 — Escolher à mão a cor da luz
- **Regra:** Calcule manualmente a cor mais clara da borda/realce em vez de sobrepor branco semitransparente.
- **Quando usar:** Ao criar realces superiores em botões elevados ou bordas inferiores de elementos embutidos.
- **Quando não usar:** Quando não há perda perceptível de saturação (ex.: superfícies já neutras); em geral, prefira a cor escolhida a olho.
- **Exemplo certo:** Um azul saturado com versão mais clara e saturada calculada manualmente para a borda superior.
- **Exemplo errado:** `rgba(255,255,255,0.1)` sobre um azul forte, lavando a saturação e deixando a cor acinzentada.
- **Fonte:** 06-creating-depth.md, seção "Raised elements" (pp. 176–177, PDF).

### Regra 3 — Sombras curtas e nítidas para relevo sutil
- **Regra:** Em sombras de elevação baixa, use deslocamento vertical pequeno e raio de desfoque bem curto, criando bordas nítidas.
- **Quando usar:** Sombra de um elemento levemente elevado (ex.: botão), visível apenas abaixo dele.
- **Quando não usar:** Em elementos muito acima da página, que exigem sombras maiores e mais difusas.
- **Exemplo certo:** Sombra de 1–2 px de deslocamento vertical com blur de poucos pixels apenas sob o botão.
- **Exemplo errado:** Sombra difusa e ampla distribuída ao redor do botão, fazendo-o parecer flutuar muito alto.
- **Fonte:** 06-creating-depth.md, seção "Raised elements" (pp. 176–177, PDF).

### Regra 4 — Usar sombras para expressar elevação (eixo Z)
- **Regra:** Quanto maior o desfoque e o tamanho da sombra, mais perto do usuário o elemento parece estar e mais atenção atrai; escolha a sombra pela altura desejada, não pela aparência isolada.
- **Quando usar:** Para distinguir níveis: sombra pequena em botões, média em dropdowns, grande em modais.
- **Quando não usar:** Em elementos que devem permanecer no mesmo plano do restante da página.
- **Exemplo certo:** Modal com sombra grande e difusa; dropdown com sombra média; botão com sombra pequena.
- **Exemplo errado:** Dar a um botão comum a mesma sombra de um modal, ou escolher sombras só porque "ficaram bonitas" sem relação com a hierarquia.
- **Fonte:** 06-creating-depth.md, seção "Use shadows to convey elevation" (pp. 180–184, PDF).

### Regra 5 — Definir um sistema fixo de elevação
- **Regra:** Estabeleça um conjunto pequeno de sombras (cerca de cinco), começando pela menor e pela maior e preenchendo os intermediários em progressão aproximadamente linear.
- **Quando usar:** Em qualquer projeto com mais de um nível de superfície, para consistência e agilidade.
- **Quando não usar:** Não é necessário criar dezenas de variações intermediárias; cinco costuma bastar.
- **Exemplo certo:** Cinco tokens de sombra, do mais sutil ao mais amplo, aplicados de forma consistente.
- **Exemplo errado:** Cada componente com um box-shadow improvisado e único, sem escala comum.
- **Fonte:** 06-creating-depth.md, seção "Establishing an elevation system" (pp. 182–183, PDF).

### Regra 6 — Usar sombra para sinalizar interação
- **Regra:** Altere a sombra durante a interação para mostrar movimento no eixo Z: ganhar sombra ao arrastar/selecionar e reduzi-la ou removê-la ao pressionar.
- **Quando usar:** Itens arrastáveis (reordenação), botões no estado de clique/pressionado.
- **Quando não usar:** Em interações sem relação com elevação (ex.: apenas foco por teclado, que costuma pedir realce próprio).
- **Exemplo certo:** Item da lista ganha sombra ao ser clicado para arrastar; botão troca para sombra menor/ausente ao pressionar.
- **Exemplo errado:** Botão que aumenta a sombra ao ser pressionado, parecendo subir em vez de afundar.
- **Fonte:** 06-creating-depth.md, seção "Combining shadows with interaction" (pp. 183–184, PDF).

### Regra 7 — Sombras em duas camadas
- **Regra:** Combine duas sombras: uma maior e mais suave, com deslocamento e blur maiores (luz direta), e outra mais justa e escura, com deslocamento e blur menores (área junto à base sem luz ambiente).
- **Quando usar:** Em superfícies elevadas que precisam de sombra sutil e, ao mesmo tempo, contorno nítido junto à borda.
- **Quando não usar:** Em estilos planos com sombras sólidas de desfoque zero; não use a mesma intensidade nas duas camadas em todas as altitudes.
- **Exemplo certo:** Card com sombra ampla e suave + segunda sombra escura curta colada na base.
- **Exemplo errado:** Uma única sombra forte e difusa, ou duas sombras idênticas sobrepostas sem papéis distintos.
- **Fonte:** 06-creating-depth.md, seção "Shadows can have two parts" (pp. 186–188, PDF).

### Regra 8 — Atenuar a sombra de contato conforme a altura
- **Regra:** Na técnica de duas sombras, torne a segunda sombra (escura e justa) mais discreta quanto maior a elevação, chegando a quase desaparecer no topo da escala.
- **Quando usar:** Ao montar a escala de elevação com sombras duplas.
- **Quando não usar:** Em elementos mais próximos da superfície (elevação baixa), onde essa sombra deve ser bem distinta.
- **Exemplo certo:** Sombra de contato forte em um botão baixo e quase invisível em um modal alto.
- **Exemplo errado:** Manter a mesma sombra escura de contato em todos os níveis, fazendo modais parecerem colados à página.
- **Fonte:** 06-creating-depth.md, seção "Accounting for elevation" (pp. 188–189, PDF).

### Regra 9 — Profundidade sem sombras: contraste de cor e sombra sólida
- **Regra:** Em designs planos, crie profundidade clareando o elemento em relação ao fundo para elevá-lo e escurecendo-o para embuti-lo; ou use sombras sólidas curtas, com deslocamento vertical e sem desfoque.
- **Quando usar:** Em interfaces de estética flat que ainda precisam indicar planos e hierarquia.
- **Quando não usar:** Não como substituto de sombras suaves quando o objetivo é realismo; a sombra sólida serve ao visual plano.
- **Exemplo certo:** Card mais claro que o fundo; botão com uma faixa sólida curta deslocada para baixo, sem blur.
- **Exemplo errado:** Elemento mais escuro que o fundo para parecer elevado, ou sombra sólida com blur grande (deixa de ser plana).
- **Fonte:** 06-creating-depth.md, seção "Even flat designs can have depth" (pp. 190–192, PDF).

### Regra 10 — Sobrepor elementos para criar camadas
- **Regra:** Posicione elementos cruzando transições entre fundos, excedendo o contêiner ou ultrapassando os limites do pai, para evidenciar camadas.
- **Quando usar:** Cards, mídias, controles de carrossel e blocos que possam transbordar levemente o pai ou um limite de fundo.
- **Quando não usar:** Quando o layout exige alinhamento estrito ou contenção total sem risco de quebra; evite sobreposição sem espaçamento entre imagens.
- **Exemplo certo:** Card deslocado sobre a fronteira entre duas seções de fundo; controle de carrossel sobreposto à borda da imagem.
- **Exemplo errado:** Colocar todos os elementos integralmente dentro de seus contêineres, sem cruzamento de limites, ou sobrepor imagens encostadas sem separação.
- **Fonte:** 06-creating-depth.md, seção "Overlap elements to create layers" (pp. 194–195, PDF).

### Regra 11 — Borda invisível em imagens sobrepostas
- **Regra:** Ao sobrepor imagens, aplique uma borda da cor do fundo para garantir um pequeno intervalo entre elas e evitar conflito visual.
- **Quando usar:** Em composições com imagens sobrepostas de cores/conteúdos diferentes.
- **Quando não usar:** Quando as imagens já têm espaçamento claro ou fundo próprio que as separe naturalmente.
- **Exemplo certo:** Duas fotos sobrepostas com uma borda espessa na cor do fundo, criando respiro entre elas.
- **Exemplo errado:** Imagens sobrepostas diretamente, sem borda ou folga, gerando choque visual nas bordas.
- **Fonte:** 06-creating-depth.md, seção "Overlapping images" (pp. 195–196, PDF).
