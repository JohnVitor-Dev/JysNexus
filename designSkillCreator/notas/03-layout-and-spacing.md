# Notas — 03-layout-and-spacing.md

> Fonte: refactoring-ui-md/capitulos/03-layout-and-spacing.md

## Regras

### Regra 1 — Comece com espaço de sobra e remova até o ponto certo
- **Regra:** Inicie o layout dando mais espaço em branco do que parece necessário e vá removendo até ficar satisfatório, em vez de adicionar espaço apenas quando algo parece apertado.
- **Quando usar:** Ao definir margens, paddings e respiro entre elementos de uma interface; o excesso percebido em um elemento isolado costuma ficar adequado no contexto da UI completa.
- **Quando não usar:** Em dashboards ou telas densas onde muitos dados precisam caber de uma vez; nesse caso, compacte de forma deliberada, não por padrão.
- **Exemplo certo:** Começar um bloco com padding generoso e reduzi-lo até alcançar a densidade agradável.
- **Exemplo errado:** Acrescentar margem mínima só até o elemento parar de parecer ruim, deixando o layout apenas "não quebrado" e nunca bom.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Start with too much white space", páginas 66–69.

### Regra 2 — Use uma escala de espaçamento e tamanhos definida de antemão
- **Regra:** Restrinja medidas a uma escala pré-definida com base 16px e fatores/múltiplos, em que valores vizinhos nunca fiquem a menos de ~25% de distância.
- **Quando usar:** Ao escolher tamanhos de componentes, ícones, paddings e margens em qualquer projeto; acelera decisões e gera consistência.
- **Quando não usar:** Quando você está ajustando um valor isolado que exige medida fora da escala por restrição técnica real; evite, porém, ficar testando valores arbitrários pixel a pixel.
- **Exemplo certo:** Diante de um espaço insuficiente, pegar o próximo valor da escala (ex.: base 16 → 12, 16, 24, 32, 48...).
- **Exemplo errado:** Decidir entre 120px e 125px ensaiando valores um a um, ou exigir que tudo seja múltiplo de 4px sem progressão relativa.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Establish a spacing and sizing system", páginas 70–74.

### Regra 3 — Não preencha a tela inteira; dê a cada elemento o espaço de que precisa
- **Regra:** Limite larguras ao que o conteúdo realmente precisa e não estique elementos só porque há espaço disponível ou porque outro elemento é full-width.
- **Quando usar:** Em contêineres de conteúdo, formulários, textos e seções internas de layouts largos.
- **Quando não usar:** Quando o conteúdo realmente exige mais espaço (ex.: tabelas largas, dashboards); não se force a comprimir só por não ocupar a tela.
- **Exemplo certo:** Um formulário de 600px centralizado em uma tela de 1400px, com sobra nas bordas.
- **Exemplo errado:** Esticar um formulário ou card até a largura total apenas porque a barra de navegação é full-width.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "You don't have to fill the whole screen", páginas 76–78 e 82.

### Regra 4 — Reduza a prancheta ou use colunas para dar equilíbrio
- **Regra:** Se é difícil desenhar uma interface pequena em uma prancheta larga, reduza a prancheta (ex.: ~400px no mobile primeiro) e, quando um bloco estreito parecer desbalanceado em uma UI larga, divida-o em colunas em vez de alargá-lo.
- **Quando usar:** Em designs responsivos e em formulários ou textos que funcionam melhor em largura estreita.
- **Quando não usar:** Quando a interface foi concebida para ser larga por natureza; não quebre um layout em colunas artificiais sem conteúdo de apoio.
- **Exemplo certo:** Projetar primeiro para ~400px e depois ajustar; mover texto de apoio de um formulário estreito para uma coluna lateral.
- **Exemplo errado:** Alargar o formulário para ocupar a tela inteira só para preencher a área, piorando a leitura.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Shrink the canvas" e "Thinking in columns", páginas 78–81.

### Regra 5 — Prefira largura fixa ou max-width a colunas fluidas quando o elemento não deve escalar
- **Regra:** Use grid como apoio, não como obrigação: elementos como sidebars e cards devem ter largura fixa ou `max-width`, só encolhendo quando a tela ficar menor que esse valor.
- **Quando usar:** Em sidebars, cards de login, botões e componentes cujo tamanho ideal não depende da largura do viewport.
- **Quando não usar:** Quando você realmente quer que o elemento cresça proporcionalmente ao espaço disponível; mesmo aí, evite usar porcentagem dentro de componentes que não devem escalar.
- **Exemplo certo:** Sidebar com largura fixa otimizada para o conteúdo; conteúdo principal flexível; card de login com `max-width: 500px`.
- **Exemplo errado:** Sidebar de 3/12 colunas que alarga demais em telas grandes e encolhe abaixo do razoável em telas pequenas.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Grids are overrated", páginas 84–90.

### Regra 6 — Não amarre tamanhos em relações proporcionais entre elementos
- **Regra:** Dimensione headline, corpo, padding e demais propriedades de forma independente, pois relações relativas (ex.: `em`) não se mantêm adequadas em contextos diferentes.
- **Quando usar:** Ao definir tipografia responsiva e variações de tamanho de componentes (botões grandes/pequenos).
- **Quando não usar:** Atalhos puramente de escala uniforme (ex.: um botão que é apenas um "zoom" de outro) — isso faz o componente menor parecer só reduzido, não menor de verdade.
- **Exemplo certo:** Título de 45px no desktop e 20–24px no mobile sobre corpo de 14px (~1,5–1,7x); botão pequeno com padding proporcionalmente mais apertado que o grande.
- **Exemplo errado:** Definir título como `2.5em` fixo; com corpo de 14px no mobile, o título vira 35px, grande demais.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Relative sizing doesn't scale" e "Relationships within elements", páginas 92–95.

### Regra 7 — Evite espaçamento ambíguo entre grupos
- **Regra:** Quando a associação entre elementos depende do espaço, garanta mais espaço ao redor de um grupo do que dentro dele.
- **Quando usar:** Em formulários (rótulo/input), artigos com títulos de seção, listas com marcadores e componentes horizontais.
- **Quando não usar:** Quando há separadores explícitos (borda, fundo, divisor) que já deixam claro o agrupamento.
- **Exemplo certo:** Maior margem entre cada par rótulo+input do que entre o rótulo e o seu input; mais espaço antes de um título de seção; lista com respiro maior entre itens que a altura de linha de um item.
- **Exemplo errado:** Mesma margem abaixo do rótulo e abaixo do input, e espaço entre bullets igual à altura de linha, deixando o usuário em dúvida sobre qual rótulo pertence a qual campo.
- **Fonte:** refactoring-ui-md/capitulos/03-layout-and-spacing.md, "Avoid ambiguous spacing", páginas 96–99.
