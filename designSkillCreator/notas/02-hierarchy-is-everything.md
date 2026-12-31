# Notas — 02-hierarchy-is-everything.md

> Fonte: refactoring-ui-md/capitulos/02-hierarchy-is-everything.md

## Regras

### Regra 1 — Hierarquia antes de estética
- **Regra:** Destaque o que é importante e reduza o peso visual do secundário para que a interface não pareça uma competição de atenção.
- **Quando usar:** Em qualquer tela com múltiplos elementos de importâncias diferentes.
- **Quando não usar:** Não há caso em que todos os elementos devam ter o mesmo peso; se parecem ter, reavalie a hierarquia.
- **Exemplo certo:** Destacar título e ação principal e dar cor mais suave a datas e metadados.
- **Exemplo errado:** Texto, imagens e botões com contraste e peso iguais, formando uma "parede" de conteúdo.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 36–37 ("Not all elements are equal").

### Regra 2 — Não depender só do tamanho da fonte
- **Regra:** Use peso e cor para criar hierarquia em vez de apenas aumentar o título e diminuir o texto de apoio.
- **Quando usar:** Sempre que precisar diferenciar primário, secundário e terciário mantendo legibilidade.
- **Quando não usar:** Em títulos grandes, pesos abaixo de 400 podem ser usados; no corpo de texto, evite-os.
- **Exemplo certo:** Título mais escuro/negrito em tamanho moderado; texto de apoio em cinza mais suave em tamanho legível.
- **Exemplo errado:** Título gigante e texto de apoio minúsculo ou em peso leve (<400) difícil de ler.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 38–41 ("Size isn't everything").

### Regra 3 — Paleta e pesos enxutos
- **Regra:** Limite a interface a duas ou três cores de texto e a dois pesos de fonte.
- **Quando usar:** Na definição de tokens tipográficos e de cor de uma UI.
- **Quando não usar:** Conteúdo editorial/documental pode precisar de mais variações, desde que justificadas.
- **Exemplo certo:** Escuro para primário, cinza para secundário, cinza claro para terciário; peso 400/500 e 600/700.
- **Exemplo errado:** Muitos tons de cinza e vários pesos intermediários espalhados pela tela.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 40–41 ("Size isn't everything").

### Regra 4 — Texto suave em fundo colorido com cor própria
- **Regra:** Em fundos coloridos, reduza contraste escolhendo uma cor da mesma matiz ajustada em saturação e luminosidade, em vez de usar cinza ou opacidade.
- **Quando usar:** Texto secundário/terciário sobre botões, faixas ou cartões coloridos, inclusive sobre imagem.
- **Quando não usar:** Texto sobre fundo branco/neutro, onde reduzir contraste com cinza funciona bem.
- **Exemplo certo:** Texto em tom mais claro/escuro da mesma família do fundo, reduzindo o contraste sem parecer apagado.
- **Exemplo errado:** Texto branco com opacidade reduzida (parece desabilitado e deixa o fundo transparecer) ou cinza sobre cor.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 42–45 ("Don't use grey text on colored backgrounds").

### Regra 5 — Ênfase por desênfase dos concorrentes
- **Regra:** Quando o elemento principal não se destaca, reduza o destaque dos elementos que competem com ele em vez de reforçar mais o principal.
- **Quando usar:** Itens ativos de navegação, barras laterais e áreas que disputam atenção com o conteúdo.
- **Quando não usar:** Não se aplica quando o elemento secundário precisa permanecer fortemente visível por função (ex.: alerta crítico).
- **Exemplo certo:** Itens inativos da navegação em cor mais suave; sidebar sem cor de fundo própria.
- **Exemplo errado:** Inativos tão fortes quanto o ativo; sidebar colorida competindo com o conteúdo principal.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 46–47 ("Emphasize by de-emphasizing").

### Regra 6 — Rótulos como último recurso
- **Regra:** Evite o formato "rótulo: valor"; use o próprio formato do dado ou incorpore o rótulo ao valor, e quando o rótulo for necessário, trate-o como conteúdo secundário.
- **Quando usar:** Ao exibir dados em cards/listas. Exceção: quando o usuário procura pelo rótulo (ex.: especificações técnicas), destaque o rótulo e apenas suavize o valor.
- **Quando não usar:** Em formulários, onde o rótulo é necessário para acessibilidade e compreensão.
- **Exemplo certo:** "12 left in stock" (ou "12 em estoque"), "3 bedrooms", e-mail e preço sem rótulo; em dashboard, rótulo menor e mais claro que o dado.
- **Exemplo errado:** "In stock: 12", "Bedrooms: 3" com rótulo e valor com o mesmo peso; rótulo maior que o valor em um card comum.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 48–52 ("Labels are a last resort").

### Regra 7 — Separar hierarquia visual da hierarquia do documento
- **Regra:** Escolha tags por semântica, mas estilize-as conforme a hierarquia visual que a tela precisa, sem herdar o tamanho padrão da tag.
- **Quando usar:** Em UIs de aplicação com títulos de seção que funcionam mais como rótulos do que como manchetes.
- **Quando não usar:** Conteúdo documental (artigos, documentação) pode seguir o tamanho padrão de h1–h6.
- **Exemplo certo:** Um `h1` "Manage Account" pequeno e discreto; título de seção oculto visualmente quando o conteúdo fala por si.
- **Exemplo errado:** Fazer o título da página enorme só porque usou `h1`; deixar o título da seção roubar o foco do conteúdo.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 54–55 ("Separate visual hierarchy from document hierarchy").

### Regra 8 — Equilibrar peso e contraste
- **Regra:** Compense elementos mais pesados reduzindo o contraste deles e reforce elementos de baixo contraste aumentando seu peso/espessura.
- **Quando usar:** Ícones sólidos ao lado de texto e bordas finas com cores suaves.
- **Quando não usar:** Não use aumento de peso para mascarar contraste insuficiente de acessibilidade em texto.
- **Exemplo certo:** Ícone em cor mais suave ao lado do texto; borda de 2px em cor suave em vez de 1px escura.
- **Exemplo errado:** Ícone sólido na mesma cor/contraste do texto; escurecer uma borda fina até deixar o layout agressivo e ruidoso.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 56–59 ("Balance weight and contrast").

### Regra 9 — Hierarquia de ações antes da semântica
- **Regra:** Classifique cada ação como primária, secundária ou terciária e estilize conforme a importância na página; ações destrutivas só recebem destaque de primária quando realmente forem a ação principal.
- **Quando usar:** Páginas com múltiplas ações e fluxos com exclusão/confirmação.
- **Quando não usar:** Não há motivo para dar estilo de primária a toda ação que "parece importante"; semântica não substitui hierarquia.
- **Exemplo certo:** Primária sólida e contrastante; secundária em outline/cor suave; terciária como link; exclusão secundária abre confirmação onde vira primária vermelha.
- **Exemplo errado:** Vários botões sólidos coloridos disputando atenção; botão de excluir grande e vermelho mesmo quando não é a ação principal da página.
- **Fonte:** refactoring-ui-md/capitulos/02-hierarchy-is-everything.md, p. 60–62 ("Semantics are secondary").
