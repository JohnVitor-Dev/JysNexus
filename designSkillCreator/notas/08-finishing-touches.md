# Notas — 08-finishing-touches.md

> Fonte: refactoring-ui-md/capitulos/08-finishing-touches.md

## Regras

### Regra 1 — Potencialize os componentes padrão
- **Regra:** Para dar personalidade sem adicionar elementos novos, reestilize o que já existe: ícones no lugar de marcadores, aspas maiores e coloridas, links com cor/peso/underline e checkboxes/radios com a cor da marca nos estados selecionados.
- **Quando usar:** Quando a interface está correta, mas sem graça, e já contém listas, citações, links ou campos de formulário.
- **Quando não usar:** O capítulo não define contraindicação; os ícones devem fazer sentido para o conteúdo (genéricos como check e seta servem em muitos casos; um cadeado comunica melhor uma lista de segurança).
- **Exemplo certo:** Lista de recursos de segurança com ícone de cadeado e checkbox selecionado na cor da marca.
- **Exemplo errado:** Manter marcadores e controles nativos sem tratamento quando se busca um visual mais polido.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 220-222, seção “Supercharge the defaults”.

### Regra 2 — Use bordas de acento para adicionar cor
- **Regra:** Adicione uma faixa ou borda colorida a partes da interface que seriam sem graça — topo de card, item ativo de navegação, lateral de alerta, abaixo de um título ou topo do layout.
- **Quando usar:** Quando falta cor ou destaque visual e não há fotografia/ilustração para assumir esse papel.
- **Quando não usar:** Não há contraindicação explícita no capítulo.
- **Exemplo certo:** Alerta com uma faixa colorida na lateral ou item ativo da navegação marcado por um acento.
- **Exemplo errado:** Deixar cards e alertas totalmente monocromáticos quando o objetivo é justamente adicionar destaque visual.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 224-226, seção “Add color with accent borders”.

### Regra 3 — Decore fundos sem atrapalhar o conteúdo
- **Regra:** Para quebrar a monotonia, altere a cor de fundo de painéis/seções, use gradiente com duas matizes a até cerca de 30° de distância, ou aplique padrão repetido, forma geométrica ou ilustração simples sempre com contraste baixo.
- **Quando usar:** Quando hierarquia, espaçamento e tipografia já estão bons, mas o design ainda parece plano.
- **Quando não usar:** Evite padrões e ilustrações de contraste alto, que interferem na leitura; evite gradientes com matizes muito distantes entre si.
- **Exemplo certo:** Painel com fundo levemente diferente ou gradiente entre duas cores próximas; padrão suave que não compete com o texto.
- **Exemplo errado:** Padrão de fundo com contraste forte atrás do conteúdo ou gradiente entre cores sem relação.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 228-232, seção “Decorate your backgrounds”.

### Regra 4 — Trate o estado vazio como parte do produto
- **Regra:** Em produtos ou recursos que dependem de conteúdo do usuário, priorize o estado vazio: use imagem ou ilustração para chamar atenção, destaque a chamada para ação e oculte abas, filtros e outras UI que ainda não têm função.
- **Quando usar:** No primeiro contato do usuário com um produto ou recurso que começa sem conteúdo.
- **Quando não usar:** O capítulo não apresenta exceção; a orientação vale para estados vazios dependentes de conteúdo gerado pelo usuário.
- **Exemplo certo:** Tela inicial vazia com ilustração, CTA em destaque e sem filtros/abas inúteis.
- **Exemplo errado:** Entregar o recurso exibindo apenas uma tela vazia com abas e filtros que não fazem nada até haver conteúdo.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 234-236, seção “Don’t overlook empty states”.

### Regra 5 — Prefira alternativas às bordas para separar elementos
- **Regra:** Antes de recorrer a uma borda, crie separação com box-shadow sutil, fundos de cores ligeiramente diferentes ou mais espaço; bordas em excesso deixam o layout poluído.
- **Quando usar:** Quando for preciso distinguir elementos ou grupos adjacentes.
- **Quando não usar:** O box-shadow funciona melhor quando o elemento não tem a mesma cor do fundo; se já existem fundos diferentes, teste remover a borda, pois ela pode ser desnecessária.
- **Exemplo certo:** Dois elementos com fundos levemente distintos e sem borda; grupos separados apenas por espaçamento extra.
- **Exemplo errado:** Colocar bordas em todas as separações, inclusive onde já há diferença de cor de fundo.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 238-241, seção “Use fewer borders”.

### Regra 6 — Questione o formato convencional dos componentes
- **Regra:** Não trate a aparência tradicional de um componente como obrigatória: dropdowns podem ter seções, colunas, texto de apoio e ícones; tabelas podem agrupar colunas relacionadas que não precisam ser ordenáveis e incluir imagens ou cor; um grupo importante de radios pode virar cards selecionáveis.
- **Quando usar:** Quando a convenção limita a hierarquia ou a utilidade do componente e um pouco de liberdade melhora a interface.
- **Quando não usar:** O capítulo lembra que restrições também são poderosas; liberdade é útil apenas em alguns casos, não como regra para abandonar padrões que já funcionam.
- **Exemplo certo:** Dropdown em colunas com ícones e texto de apoio; tabela que combina colunas relacionadas não ordenáveis; radios como cards selecionáveis.
- **Exemplo errado:** Dropdown sempre como lista simples; tabela sempre com uma coluna por dado; radios sempre como pilha de rótulos com círculos.
- **Fonte:** refactoring-ui-md/capitulos/08-finishing-touches.md, p. 242-246, seção “Think outside the box”.
