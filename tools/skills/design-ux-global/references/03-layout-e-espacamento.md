# Layout e Espaçamento

Regras consolidadas sobre espaço em branco, escalas de medida, uso da tela, colunas, grids, dimensionamento independente e agrupamento por proximidade.

- **Fonte:** `03-layout-and-spacing.md`

## LAY-01 — Comece com espaço de sobra e remova até o ponto certo
- **Regra:** Inicie o layout com mais espaço em branco do que parece necessário e vá reduzindo até ficar satisfatório, em vez de adicionar espaço só quando algo parece apertado.
- **Quando usar:** Ao definir margens, paddings e respiro entre elementos; excesso isolado costuma ficar adequado na UI completa.
- **Quando não usar:** Em dashboards ou telas densas onde muitos dados precisam caber de uma vez; compacte de forma deliberada, não por padrão.
- **Certo:** Começar um bloco com padding generoso e reduzi-lo até a densidade agradável.
- **Errado:** Acrescentar margem mínima só até parar de parecer quebrado.
- **Fonte:** `03-layout-and-spacing.md` — Regra 1 ("Start with too much white space", pp. 66–69).

## LAY-02 — Use escala de espaçamento e tamanhos pré-definida
- **Regra:** Restrinja medidas a uma escala pré-definida com base 16px e fatores/múltiplos, em que valores vizinhos não fiquem a menos de ~25% de distância.
- **Quando usar:** Ao escolher tamanhos de componentes, ícones, paddings e margens em qualquer projeto.
- **Quando não usar:** Apenas em ajuste isolado com restrição técnica real; evite ensaiar valores arbitrariamente pixel a pixel.
- **Certo:** Diante de espaço insuficiente, pegar o próximo passo da escala (ex.: base 16 → 12, 16, 24, 32, 48...).
- **Errado:** Testar 120px vs 125px um a um, ou exigir tudo múltiplo de 4px sem progressão relativa.
- **Fonte:** `03-layout-and-spacing.md` — Regra 2 ("Establish a spacing and sizing system", pp. 70–74).

## LAY-03 — Não preencha a tela inteira; dê a cada elemento o espaço necessário
- **Regra:** Limite larguras ao que o conteúdo precisa e não estique elementos só porque há espaço disponível ou porque outro elemento é full-width.
- **Quando usar:** Em contêineres de conteúdo, formulários, textos e seções internas de layouts largos.
- **Quando não usar:** Quando o conteúdo realmente exige mais espaço (ex.: tabelas largas, dashboards).
- **Certo:** Formulário de 600px centralizado em tela de 1400px, com sobra nas bordas.
- **Errado:** Esticar formulário ou card até a largura total só porque a barra de navegação é full-width.
- **Fonte:** `03-layout-and-spacing.md` — Regra 3 ("You don't have to fill the whole screen", pp. 76–78 e 82).

## LAY-04 — Reduza a prancheta ou use colunas para dar equilíbrio
- **Regra:** Se é difícil desenhar uma interface pequena em prancheta larga, reduza a prancheta (ex.: ~400px mobile primeiro); se um bloco estreito parecer desbalanceado em UI larga, divida em colunas em vez de alargá-lo.
- **Quando usar:** Em designs responsivos e formulários/textos que funcionam melhor em largura estreita.
- **Quando não usar:** Quando a interface é larga por natureza; não crie colunas artificiais sem conteúdo de apoio.
- **Certo:** Projetar primeiro para ~400px e ajustar depois; mover texto de apoio de um formulário estreito para coluna lateral.
- **Errado:** Alargar o formulário para ocupar a tela toda, piorando a leitura.
- **Fonte:** `03-layout-and-spacing.md` — Regra 4 ("Shrink the canvas" e "Thinking in columns", pp. 78–81).

## LAY-05 — Prefira largura fixa ou max-width a colunas fluidas quando não deve escalar
- **Regra:** Use grid como apoio, não como obrigação: sidebars e cards devem ter largura fixa ou `max-width`, encolhendo apenas quando a tela for menor que esse valor.
- **Quando usar:** Em sidebars, cards de login, botões e componentes cujo tamanho ideal independe da largura do viewport.
- **Quando não usar:** Quando o elemento deve realmente crescer proporcionalmente ao espaço disponível.
- **Certo:** Sidebar com largura fixa otimizada para o conteúdo; conteúdo principal flexível; card de login com `max-width: 500px`.
- **Errado:** Sidebar de 3/12 colunas que fica larga demais em telas grandes e estreita demais em telas pequenas.
- **Fonte:** `03-layout-and-spacing.md` — Regra 5 ("Grids are overrated", pp. 84–90).

## LAY-06 — Não amarre tamanhos em relações proporcionais entre elementos
- **Regra:** Dimensione headline, corpo, padding e demais propriedades de forma independente, pois relações relativas (ex.: `em`) não se mantêm adequadas em contextos diferentes.
- **Quando usar:** Em tipografia responsiva e variações de tamanho de componentes (botões grandes/pequenos).
- **Quando não usar:** Escala uniforme ("zoom") faz o componente menor parecer só reduzido, não projetado para aquele tamanho.
- **Certo:** Título de 45px no desktop e 20–24px no mobile sobre corpo de 14px (~1,5–1,7x); botão pequeno com padding proporcionalmente mais apertado.
- **Errado:** Título fixo em `2.5em`: com corpo de 14px no mobile vira 35px, grande demais.
- **Fonte:** `03-layout-and-spacing.md` — Regra 6 ("Relative sizing doesn't scale" e "Relationships within elements", pp. 92–95).

## LAY-07 — Evite espaçamento ambíguo entre grupos
- **Regra:** Quando a associação entre elementos depende do espaço, garanta mais espaço ao redor de um grupo do que dentro dele.
- **Quando usar:** Em formulários (rótulo/input), artigos com títulos de seção, listas com marcadores e componentes horizontais.
- **Quando não usar:** Quando já existem separadores explícitos (borda, fundo, divisor) deixando claro o agrupamento.
- **Certo:** Maior margem entre cada par rótulo+input do que entre o rótulo e seu input; mais espaço antes de título de seção; maior respiro entre itens de lista que a entrelinha do item.
- **Errado:** Mesma margem abaixo do rótulo e abaixo do input, deixando dúvida sobre qual rótulo pertence a qual campo.
- **Fonte:** `03-layout-and-spacing.md` — Regra 7 ("Avoid ambiguous spacing", pp. 96–99).
