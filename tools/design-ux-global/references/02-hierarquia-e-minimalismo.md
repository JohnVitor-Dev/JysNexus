# Hierarquia Visual, Ações, Estética e Minimalismo

Regras consolidadas sobre hierarquia de informação e ações, uso de rótulos, equilíbrio peso/contraste, sinal versus ruído e minimalismo utilitário.

- **Fontes:** `02-hierarchy-is-everything.md`, `08-finishing-touches.md`, `8.md`, `ten-usability-heuristics.md` (H8)

## HIE-01 — Hierarquia antes de estética
- **Regra:** Destaque o que é importante e reduza o peso visual do secundário para que a interface não vire uma competição de atenção.
- **Quando usar:** Em qualquer tela com múltiplos elementos de importâncias diferentes.
- **Quando não usar:** Não há caso em que todos os elementos devam ter o mesmo peso; se parecem ter, reavalie a hierarquia.
- **Certo:** Destacar título e ação principal e suavizar datas e metadados.
- **Errado:** Texto, imagens e botões com contraste e peso iguais formando uma "parede" de conteúdo.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 1 ("Not all elements are equal", pp. 36–37).

## HIE-02 — Não dependa só do tamanho da fonte
- **Regra:** Use peso e cor para criar hierarquia em vez de apenas aumentar o título e diminuir o texto de apoio.
- **Quando usar:** Sempre que diferenciar primário, secundário e terciário mantendo legibilidade.
- **Quando não usar:** Pesos abaixo de 400 podem ser usados em títulos grandes, mas devem ser evitados no corpo de texto.
- **Certo:** Título mais escuro/negrito em tamanho moderado e apoio em cinza suave em tamanho legível.
- **Errado:** Título gigante e apoio minúsculo ou em peso leve (<400) difícil de ler.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 2 ("Size isn't everything", pp. 38–41).

## HIE-03 — Limite cores de texto e pesos de fonte
- **Regra:** Restrinja a interface a duas ou três cores de texto e a dois pesos de fonte.
- **Quando usar:** Na definição de tokens tipográficos e de cor de uma UI.
- **Quando não usar:** Conteúdo editorial/documental pode exigir mais variações, desde que justificadas.
- **Certo:** Escuro para primário, cinza para secundário, cinza claro para terciário; pesos 400/500 e 600/700.
- **Errado:** Muitos tons de cinza e vários pesos intermediários espalhados pela tela.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 3 ("Size isn't everything", pp. 40–41).

## HIE-04 — Em fundo colorido, use cor da mesma matiz para texto suave
- **Regra:** Sobre fundos coloridos, reduza contraste usando uma cor da mesma matiz ajustada em saturação e luminosidade, em vez de cinza ou opacidade reduzida.
- **Quando usar:** Texto secundário/terciário sobre botões, faixas ou cartões coloridos (inclusive sobre imagem).
- **Quando não usar:** Sobre fundo branco ou neutro, reduzir contraste com cinza funciona bem.
- **Certo:** Texto em tom mais claro ou escuro da mesma família do fundo.
- **Errado:** Texto branco com opacidade reduzida (parece desabilitado e deixa o fundo vazar) ou cinza sobre cor.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 4 ("Don't use grey text on colored backgrounds", pp. 42–45).

## HIE-05 — Ênfase por desênfase dos concorrentes
- **Regra:** Quando o elemento principal não se destaca, reduza o destaque dos elementos que competem com ele em vez de reforçar ainda mais o principal.
- **Quando usar:** Itens ativos de navegação, barras laterais e áreas que disputam atenção com o conteúdo.
- **Quando não usar:** Quando o elemento secundário precisa permanecer fortemente visível por função (ex.: alerta crítico).
- **Certo:** Itens inativos de navegação em cor mais suave; sidebar sem cor de fundo própria.
- **Errado:** Inativos tão fortes quanto o ativo; sidebar colorida competindo com o conteúdo principal.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 5 ("Emphasize by de-emphasizing", pp. 46–47).

## HIE-06 — Rótulos como último recurso (exceto quando necessários)
- **Regra:** Evite o formato "rótulo: valor"; use o próprio formato do dado ou incorpore o rótulo ao valor e, quando necessário, trate-o como secundário.
- **Quando usar:** Ao exibir dados em cards/listas; exceção: quando o usuário procura pelo rótulo (ex.: especificações técnicas), destaque o rótulo e suavize o valor.
- **Quando não usar:** Em formulários, onde o rótulo é necessário para acessibilidade e compreensão.
- **Certo:** "12 em estoque", "3 quartos", e-mail e preço sem rótulo; em dashboard, rótulo menor e mais claro que o valor.
- **Errado:** "Estoque: 12", "Quartos: 3" com mesmo peso; rótulo maior que o valor em card comum.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 6 ("Labels are a last resort", pp. 48–52).

## HIE-07 — Separe hierarquia visual da hierarquia do documento
- **Regra:** Escolha tags HTML por semântica, mas estilize-as conforme a hierarquia visual necessária, sem herdar o tamanho padrão da tag.
- **Quando usar:** Em UIs de aplicação com títulos de seção que funcionam como rótulos discretos.
- **Quando não usar:** Conteúdo documental (artigos, documentação) pode seguir o tamanho padrão de h1–h6.
- **Certo:** Um `h1` "Gerenciar conta" discreto; título de seção visualmente oculto quando o conteúdo fala por si.
- **Errado:** Fazer o título da página enorme só porque é `h1`, roubando foco do conteúdo.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 7 ("Separate visual hierarchy from document hierarchy", pp. 54–55).

## HIE-08 — Equilibre peso e contraste
- **Regra:** Compense elementos mais pesados reduzindo seu contraste e reforce elementos de baixo contraste aumentando peso/espessura.
- **Quando usar:** Ícones sólidos ao lado de texto e bordas finas com cores suaves.
- **Quando não usar:** Não use aumento de peso para mascarar contraste insuficiente de acessibilidade em texto.
- **Certo:** Ícone em cor mais suave ao lado do texto; borda de 2px em cor suave em vez de 1px escura.
- **Errado:** Ícone sólido com mesmo contraste do texto; escurecer borda fina até deixar o layout agressivo.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 8 ("Balance weight and contrast", pp. 56–59).

## HIE-09 — Hierarquia de ações antes da semântica
- **Regra:** Classifique cada ação como primária, secundária ou terciária e estilize conforme sua importância na página; ações destrutivas só viram primárias quando realmente forem a ação principal.
- **Quando usar:** Páginas com múltiplas ações e fluxos de exclusão/confirmação.
- **Quando não usar:** Não dê estilo de primária a toda ação que "parece importante"; semântica não substitui hierarquia.
- **Certo:** Primária sólida e contrastante; secundária em outline/cor suave; terciária como link; exclusão secundária abre confirmação onde vira primária vermelha.
- **Errado:** Vários botões sólidos coloridos disputando atenção; botão de excluir grande e vermelho quando não é a ação principal.
- **Fonte:** `02-hierarchy-is-everything.md` — Regra 9 ("Semantics are secondary", pp. 60–62).

## HIE-10 — Aparência integra a percepção de usabilidade
- **Regra:** Trate a estética como parte da usabilidade, pois usuários julgam a interface em milissegundos e a percebem como mais fácil de usar.
- **Quando usar:** Em qualquer produto, sobretudo na tela inicial e em fluxos de primeira visita.
- **Quando não usar:** Não sacrifique clareza nem esconda problemas reais de usabilidade atrás de visual bonito.
- **Certo:** Home com identidade coerente, tipografia legível e conteúdo útil acima da dobra.
- **Errado:** Animações e imagens chamativas enquanto o formulário principal é confuso.
- **Fonte:** `8.md` — Regra 1 ("Why Not Just 'Minimalist' Design? Do Aesthetics Really Matter?").

## HIE-11 — Minimalismo significa manter só o necessário (não cortar o útil)
- **Regra:** Remova elementos que não apoiam a tarefa do usuário, mantendo tudo o que é necessário para executá-la; visual "clean" ou flat não garante o heurístico.
- **Quando usar:** Em qualquer tela ou fluxo ao priorizar conteúdo, funcionalidades e elementos visuais.
- **Quando não usar:** Não omita contexto, navegação ou ajuda necessária; não rejeite interfaces visualmente densas que entregam apenas o necessário.
- **Certo:** Página que explica o que o produto faz, mostra recursos-chave e oferece ação clara; site denso mas bem organizado (caso 16Personalities).
- **Errado:** Home com apenas um campo de texto sem explicação do serviço (caso HelloBar); omitir navegação para parecer minimalista.
- **Fonte:** `8.md` — Regras 2 e 3; `ten-usability-heuristics.md` — H8 ("Aesthetic and Minimalist Design").

## HIE-12 — Aplique os cinco princípios clássicos de design visual
- **Regra:** Use escala, hierarquia visual, equilíbrio, contraste e princípios de Gestalt para comunicar visualmente com eficácia.
- **Quando usar:** Ao compor telas e revisar a organização visual de qualquer layout.
- **Quando não usar:** Não substitui conteúdo nem arquitetura de informação; os princípios organizam, não criam informação.
- **Certo:** Título dominante, agrupamentos claros por proximidade e contraste entre ação primária e secundária.
- **Errado:** Tudo com o mesmo peso visual, sem hierarquia nem agrupamento perceptível.
- **Fonte:** `8.md` — Regra 4 ("Communicate visually by using known design principles.").

## HIE-13 — Maximize sinal, minimize ruído e dê propósito a cada elemento
- **Regra:** Priorize conteúdo com alto valor informacional e elimine ruído (decoração pura, jargão, imagens ruins); todo elemento, inclusive o espaço negativo, deve ter propósito ligado à tarefa.
- **Quando usar:** Em revisões de conteúdo/interface e ao decidir o que fica visível por padrão (detalhes raros podem usar divulgação progressiva).
- **Quando não usar:** Não confunda "enxuto" com esconder informação necessária; não decore só para "não parecer simples".
- **Certo:** Timer em modo "zen" que mostra só o tempo restante e revela controles no hover; espaçamento que orienta o olhar.
- **Errado:** Mesmo tratamento visual para links e texto não clicável; imagem decorativa que disputa atenção com a ação principal.
- **Fonte:** `8.md` — Regras 5 e 6 ("Limit the amount of 'noise' in your design.").

## HIE-14 — Adeque estética à persona, cultura e conotação positiva
- **Regra:** Use padrões visuais com conotação positiva (formas arredondadas, cores vibrantes etc.) com parcimônia e adapte cores, imagens e símbolos à persona e à cultura do público.
- **Quando usar:** Quando o produto precisa de tom acolhedor/memorável e sempre que houver público ou cultura específicos.
- **Quando não usar:** Evite visuais festivos em contextos formais, críticos ou sensíveis; não use para estereotipar nem ignorar convenções de usabilidade.
- **Certo:** App de bem-estar com formas suaves e cores quentes; adaptar cores de campanha de casamento conforme a cultura local.
- **Errado:** Confetes e cores saturadas em painel financeiro crítico; reaproveitar símbolos ocidentais globalmente sem revisão.
- **Fonte:** `8.md` — Regras 7 e 8.

## HIE-15 — Prefira alternativas às bordas para separar elementos
- **Regra:** Antes de recorrer a uma borda, separe elementos com `box-shadow` sutil, fundos de cores ligeiramente diferentes ou mais espaço.
- **Quando usar:** Quando for preciso distinguir elementos ou grupos adjacentes sem poluir o layout.
- **Quando não usar:** `box-shadow` funciona melhor quando o elemento não tem a mesma cor do fundo; se os fundos já diferem, teste remover a borda.
- **Certo:** Elementos com fundos levemente distintos sem borda; grupos separados por espaçamento extra.
- **Errado:** Colocar bordas em todas as separações, inclusive onde já há contraste de fundo.
- **Fonte:** `08-finishing-touches.md` — Regra 5 ("Use fewer borders", pp. 238–241).
