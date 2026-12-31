# Cor, Profundidade e Imagens

Regras consolidadas sobre sistema de cores em HSL, contraste acessível, uso de luz e sombras, profundidade flat, sobreposição, fotografia, overlays, ícones, screenshots, imagens de usuário e acabamento decorativo.

- **Fontes:** `05-working-with-color.md`, `06-creating-depth.md`, `07-working-with-images.md`, `08-finishing-touches.md` (R2, R3)

## Cor e Contraste

### COR-01 — Use HSL para raciocinar sobre cor
- **Regra:** Represente e ajuste cores em HSL (matiz, saturação, luminosidade) em vez de hex ou RGB, pois HSL espelha atributos perceptivos diretos.
- **Quando usar:** Ao criar ou variar cores para web (HSL é entendido por navegadores).
- **Quando não usar:** Não confunda HSL com HSB (luminosidade ≠ brilho; em HSB, 100% de brilho só é branco com saturação 0%).
- **Certo:** Gerar tons mantendo o matiz e variando saturação/luminosidade em HSL.
- **Errado:** Tentar "escurecer um pouco" um hex aleatório sem prever a mudança perceptiva.
- **Fonte:** `05-working-with-color.md` — Regra 1 ("Ditch hex for HSL", pp. 138–141).

### COR-02 — Monte paleta completa em três categorias e defina tons antes
- **Regra:** Construa a paleta com cinzas (8–10 tons), uma ou duas cores primárias (5–10 tons) e acentos/estados semânticos (5–10 tons) em escala fixa (ex.: 100–900) antes de desenhar.
- **Quando usar:** Em qualquer UI; UIs complexas (gráficos, calendários, tags) podem exigir até ~10 cores com 5–10 tons cada.
- **Quando não usar:** Não use geradores de "5 cores" como base nem crie variações infinitas com `lighten`/`darken` no CSS.
- **Certo:** Escala 100–900 definida uma vez: tom base para botão, escuro para texto, claríssimo para fundo de alerta.
- **Errado:** 35 azuis ligeiramente diferentes criados sob demanda.
- **Fonte:** `05-working-with-color.md` — Regras 2 e 3 ("You need more colors than you think" e "Define your shades up front", pp. 142–151).

### COR-03 — Aumente a saturação longe de 50% de luminosidade
- **Regra:** Em HSL, quanto mais um tom se afasta de 50% de luminosidade, mais saturação ele precisa para não parecer lavado.
- **Quando usar:** Ao gerar tons claros e escuros de qualquer cor (inclusive cinzas tingidos).
- **Quando não usar:** Se a cor base já tiver saturação muito alta, combine com rotação de matiz (COR-04).
- **Certo:** Tons extremos com saturação crescente em relação ao tom base.
- **Errado:** Mesma saturação em toda a escala, deixando pontas desbotadas.
- **Fonte:** `05-working-with-color.md` — Regra 4 ("Don't let lightness kill your saturation", pp. 152–153, 160).

### COR-04 — Rotacione a matiz em pequenas doses para clarear ou escurecer
- **Regra:** Clareie girando a matiz em direção a 60°, 180° ou 300° e escureça em direção a 0°, 120° ou 240°, aproveitando o brilho percebido diferente de cada matiz.
- **Quando usar:** Em cores claras como amarelo (gire para laranja ao escurecer) ou quando ajustar só luminosidade apaga a cor.
- **Quando não usar:** Não gire mais de 20–30°, ou a cor parecerá outra.
- **Certo:** Tons escuros de amarelo deslocados levemente para laranja quente.
- **Errado:** Girar 60° e descaracterizar a cor original.
- **Fonte:** `05-working-with-color.md` — Regra 5 ("Use perceived brightness to your advantage", pp. 153–157).

### COR-05 — Tinge os cinzas com temperatura de forma consistente
- **Regra:** Cinzas puros podem receber leve saturação azul (frio) ou amarelo/laranja (quente), aumentando a saturação nos extremos.
- **Quando usar:** Para dar caráter à interface; a intensidade fica a critério do projeto.
- **Quando não usar:** Não é obrigatório (cinzas neutros continuam válidos); evite pontas sem saturação quando o meio é tingido.
- **Certo:** Escala de cinzas azulada com mais saturação nas extremidades claras e escuras.
- **Errado:** Cinzas azulados no meio e cinzas puros nas pontas.
- **Fonte:** `05-working-with-color.md` — Regra 6 ("Greys don't have to be grey", pp. 158–160).

### COR-06 — Cumpra contraste acessível sem sacrificar hierarquia
- **Regra:** Garanta contraste ≥ 4,5:1 para texto normal (< ~18px) e ≥ 3:1 para texto grande; se texto branco exigir fundo escuro demais, inverta para texto colorido escuro sobre fundo claro.
- **Quando usar:** Em todo par texto/fundo; para texto secundário colorido em painel escuro, prefira girar matiz para tom mais brilhante (ciano, magenta, amarelo) em vez de aproximar do branco. (Use `scripts/contrast_check.py` para cálculo exato.)
- **Quando não usar:** Não aceite contraste insuficiente só pela estética nem use branco sobre cor se isso fizer elemento secundário roubar foco.
- **Certo:** Selo com texto escuro da cor da marca sobre fundo bem claro.
- **Errado:** Botão secundário com fundo tão escuro que compete com a ação principal.
- **Fonte:** `05-working-with-color.md` — Regra 7 ("Accessible doesn't have to mean ugly", pp. 162–165).

### COR-07 — Nunca comunique só pela cor
- **Regra:** Use cor apenas como reforço de informação já transmitida por ícone, rótulo, borda ou contraste claro/escuro.
- **Quando usar:** Métricas de alta/baixa, gráficos com múltiplas séries, estados, tags e erros.
- **Quando não usar:** Não dependa de distinguir vermelho de verde ou duas cores de matiz diferente sem outro sinal.
- **Certo:** Variação positiva/negativa com ícone e rótulo além da cor; linhas de gráfico diferenciadas por claridade.
- **Errado:** Métrica em que só verde/vermelho indica melhora ou piora.
- **Fonte:** `05-working-with-color.md` — Regra 8 ("Don't rely on color alone", pp. 166–168).

### COR-08 — Use bordas de acento e fundos decorativos de baixo contraste
- **Regra:** Adicione cor e ritmo com bordas/faixas de acento (topo de card, item ativo, lateral de alerta) e fundos com gradiente de duas matizes próximas (≤ ~30°) ou padrão/ilustração de baixo contraste.
- **Quando usar:** Quando hierarquia, espaçamento e tipografia já estão resolvidos, mas a interface parece monocromática ou plana.
- **Quando não usar:** Evite padrões/ilustrações de alto contraste atrás de conteúdo e gradientes com matizes muito distantes.
- **Certo:** Alerta com faixa lateral colorida; gradiente suave entre cores próximas.
- **Errado:** Padrão forte atrás do texto prejudicando a leitura.
- **Fonte:** `08-finishing-touches.md` — Regras 2 e 3 ("Add color with accent borders" e "Decorate your backgrounds", pp. 224–232).

## Profundidade e Elevação

### PRO-COR-01 — Emule luz vinda de cima com realce escolhido à mão
- **Regra:** Para elevar um elemento, use borda superior mais clara e sombra inferior; para embutir, borda inferior mais clara e sombra superior — escolhendo a cor do realce manualmente em vez de branco semitransparente.
- **Quando usar:** Botões, cards, inputs, checkboxes e áreas que comunicam relevo ou recesso.
- **Quando não usar:** Em telas planas puras ou buscando fotorrealismo excessivo; superfícies neutras podem não ter perda perceptível de saturação.
- **Certo:** Botão elevado com filete superior azul mais claro calculado à mão e sombra curta abaixo.
- **Errado:** `rgba(255,255,255,0.1)` lavando a saturação sobre azul forte, ou sombra escura acima de botão elevado.
- **Fonte:** `06-creating-depth.md` — Regras 1 e 2 ("Emulate a light source" / "Raised elements", pp. 172–179).

### PRO-COR-02 — Use sistema fixo de sombras (~5 níveis) para eixo Z e interação
- **Regra:** Defina cerca de cinco tokens de sombra em progressão quase linear — curtas e nítidas para elevação baixa, maiores e difusas para elementos altos — e altere a sombra na interação (aumentar ao arrastar, reduzir ao pressionar).
- **Quando usar:** Botões (baixa), dropdowns (média), modais (alta), itens arrastáveis e clique de botão.
- **Quando não usar:** Em elementos no mesmo plano da página ou interações sem relação com elevação (ex.: foco por teclado).
- **Certo:** Modal com sombra ampla e difusa; botão com sombra pequena que diminui ao pressionar.
- **Errado:** Cada componente com `box-shadow` improvisado; botão que aumenta sombra ao ser pressionado.
- **Fonte:** `06-creating-depth.md` — Regras 3, 4, 5 e 6 (pp. 176–184).

### PRO-COR-03 — Sombras em duas camadas com atenuação de contato
- **Regra:** Combine uma sombra ampla e suave (luz direta) com uma sombra escura e justa (contato), atenuando a sombra de contato conforme a elevação aumenta.
- **Quando usar:** Superfícies elevadas que precisam de contorno nítido na base em níveis baixos e leveza em níveis altos.
- **Quando não usar:** Em estética flat com sombra sólida de blur zero.
- **Certo:** Sombra de contato distinta em botão baixo e quase invisível em modal alto.
- **Errado:** Mesma sombra escura de contato em todos os níveis.
- **Fonte:** `06-creating-depth.md` — Regras 7 e 8 ("Shadows can have two parts" / "Accounting for elevation", pp. 186–189).

### PRO-COR-04 — Profundidade sem sombras (flat)
- **Regra:** Em designs planos, comunique elevação clareando o elemento em relação ao fundo (e escurecendo para embutir) ou usando sombras sólidas curtas sem desfoque.
- **Quando usar:** Interfaces flat que ainda precisam indicar planos e hierarquia.
- **Quando não usar:** Não substitui sombras suaves quando se busca realismo.
- **Certo:** Card mais claro que o fundo; botão com faixa sólida curta deslocada para baixo.
- **Errado:** Elemento mais escuro para parecer elevado; sombra sólida com blur grande.
- **Fonte:** `06-creating-depth.md` — Regra 9 ("Even flat designs can have depth", pp. 190–192).

### PRO-COR-05 — Sobreponha elementos e isole imagens sobrepostas
- **Regra:** Sobreponha elementos cruzando transições de fundo ou limites do contêiner para criar camadas; em imagens sobrepostas, use borda da cor do fundo como intervalo.
- **Quando usar:** Cards, mídias, controles de carrossel e composições de imagens sobrepostas.
- **Quando não usar:** Quando o layout exige alinhamento/contenção estrita ou quando as imagens já têm folga natural.
- **Certo:** Card cruzando fronteira entre seções; fotos sobrepostas com borda na cor do fundo.
- **Errado:** Fotos sobrepostas diretamente sem respiro, gerando conflito visual.
- **Fonte:** `06-creating-depth.md` — Regras 10 e 11 ("Overlap elements to create layers" / "Overlapping images", pp. 194–196).

## Imagens, Ícones e Capturas

### IMG-01 — Use fotos boas desde o início
- **Regra:** Layouts dependentes de fotografia devem usar fotos profissionais ou banco de alta qualidade desde a primeira versão, nunca placeholders improvisados.
- **Quando usar:** Sempre que o layout depender de fotografia real (hero, galeria, produto).
- **Quando não usar:** UIs puramente tipográficas/icônicas sem fotografia.
- **Certo:** Fotógrafo dedicado ou banco de imagens decente já no primeiro rascunho.
- **Errado:** Projetar com placeholder e planejar trocar depois por fotos de celular.
- **Fonte:** `07-working-with-images.md` — Regra 1 ("Use good photos", pp. 200–201).

### IMG-02 — Estabilize contraste de imagem de fundo antes de escolher cor do texto
- **Regra:** Para texto legível sobre foto, reduza a dinâmica da imagem com overlay semitransparente (preto/branco), redução de contraste + compensação de brilho, colorização (dessaturar + multiply) ou `text-shadow` difuso sem deslocamento.
- **Quando usar:** Texto sobre foto com variação grande de luminosidade.
- **Quando não usar:** Fundo já uniforme; não colorize fotos onde a cor original é essencial (produto, retrato, editorial); não use overlay opaco nem sombra dura deslocada.
- **Certo:** Camada preta semitransparente com título branco; ou foto dessaturada + cor da marca em multiply.
- **Errado:** Trocar cor do texto várias vezes sobre foto muito contrastada sem tratar a imagem.
- **Fonte:** `07-working-with-images.md` — Regras 2, 3, 4, 5 e 6 (pp. 202–206).

### IMG-03 — Não escale ícones nem screenshots além da intenção original
- **Regra:** Não amplie ícones pequenos (coloque-os em forma com fundo), não encolha ícones grandes (redesenhe simplificado no tamanho-alvo) e não reduza screenshots detalhados (capture em viewport menor, recorte ou simplifique).
- **Quando usar:** Seções de features, favicons/logos pequenos e previews de tela em cards.
- **Quando não usar:** Quando existe versão desenhada para o tamanho-alvo ou quando o screenshot é exibido perto do tamanho original.
- **Certo:** Ícone de 24px dentro de círculo colorido; logo simplificado em 16px para favicon; recorte ou mock simplificado do app.
- **Errado:** SVG de 16px ampliado para 96px; screenshot desktop reduzido 70% com texto ilegível.
- **Fonte:** `07-working-with-images.md` — Regras 7, 8 e 9 (pp. 208–213).

### IMG-04 — Controle forma de imagens do usuário e evite fusão ao fundo
- **Regra:** Exiba imagens enviadas por usuários em contêineres de proporção fixa com recorte centralizado (ex.: `background-size: cover`) e aplique sombra interna sutil quando a imagem tiver cor de fundo semelhante à UI.
- **Quando usar:** Listagens, avatares e cards com muitas imagens de usuários.
- **Quando não usar:** Quando a imagem inteira precisa ficar visível sem corte (documento, foto de produto) ou já há contraste suficiente.
- **Certo:** Cards quadrados com `cover` e `box-shadow` interna leve delimitando imagens claras.
- **Errado:** Cada imagem ditando a própria altura na grade; borda sólida brigando com as cores da foto.
- **Fonte:** `07-working-with-images.md` — Regras 10 e 11 (pp. 214–217).
