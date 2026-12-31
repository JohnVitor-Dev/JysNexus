# Notas — 05-working-with-color.md

> Fonte: refactoring-ui-md/capitulos/05-working-with-color.md

## Regras

### Regra 1 — Use HSL para raciocinar sobre cor
- **Regra:** Represente e ajuste cores em HSL (matiz, saturação, luminosidade) em vez de hex ou RGB, porque HSL usa atributos que a percepção humana entende diretamente.
- **Quando usar:** Ao criar ou variar cores para web; ajustar matiz, saturação e luminosidade de forma previsível (HSL é o que navegadores entendem).
- **Quando não usar:** Não confunda HSL com HSB (luminosidade ≠ brilho); em HSB, 100% de brilho só é branco com saturação 0%.
- **Exemplo certo:** Gerar os tons de uma cor mantendo o mesmo matiz e variando saturação/luminosidade em HSL.
- **Exemplo errado:** Tentar "escurecer um pouco" um hex aleatório sem saber o que muda na percepção.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 138–141 ("Ditch hex for HSL").

### Regra 2 — Monte uma paleta completa em três categorias
- **Regra:** Uma paleta real precisa de cinzas, uma (talvez duas) cores primárias e algumas cores de acento, cada uma com vários tons (5–10; cinzas 8–10), e não de cinco cores soltas.
- **Quando usar:** Em qualquer UI: cinzas cobrem texto, fundos, painéis e controles; primária para ações/estado ativo; acentos para destaques e estados semânticos (vermelho destrutivo, amarelo alerta, verde positivo), usados com parcimônia.
- **Quando não usar:** Não use geradores de "paleta perfeita" de 5 cores como base; UIs complexas (gráficos, calendários, tags) podem exigir até ~10 cores com 5–10 tons cada.
- **Exemplo certo:** Escala de cinzas de 8–10 tons, primária com 5–10 tons (claríssimos para fundos de alerta, escuros para texto) e acentos com múltiplos tons.
- **Exemplo errado:** Site montado só com cinco códigos hex escolhidos por um gerador.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 142–147 ("You need more colors than you think").

### Regra 3 — Defina os tons antecipadamente em escala fixa
- **Regra:** Crie uma escala fixa de tons antes de desenhar (ex.: 9 tons, de 100 a 900) e escolha apenas entre eles, em vez de gerar variações com `lighten`/`darken` no CSS.
- **Quando usar:** Ao montar o sistema de cores; escolha a base (para primária/acento, um tom que funcione como fundo de botão), depois o mais escuro (texto) e o mais claro (fundo tingido), e preencha os intervalos (700 e 300 primeiro). Em cinzas, base nas extremidades e preencha.
- **Quando não usar:** Não trate números como lei: ajuste tons com os olhos, mas evite adicionar tons novos com frequência, senão não há sistema de cor.
- **Exemplo certo:** Escala 100–900 definida uma vez e reutilizada; um alerta usa o tom escuro para texto e o claríssimo para fundo.
- **Exemplo errado:** 35 azuis ligeiramente diferentes criados sob demanda com funções de pré-processador.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 148–151 ("Define your shades up front").

### Regra 4 — Aumente a saturação longe de 50% de luminosidade
- **Regra:** Em HSL, quanto mais um tom se afasta de 50% de luminosidade, mais saturação ele precisa para não parecer lavado.
- **Quando usar:** Ao gerar tons claros e escuros de qualquer cor (inclusive cinzas tingidos), especialmente em áreas grandes da UI.
- **Quando não usar:** Se a cor base já está com saturação muito alta, combine com rotação de matiz (Regra 5) em vez de saturar mais.
- **Exemplo certo:** Tons claros e escuros com saturação crescente conforme se afastam do tom base.
- **Exemplo errado:** Manter a mesma saturação em toda a escala, deixando os extremos desbotados.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 152–153 e 160 ("Don't let lightness kill your saturation").

### Regra 5 — Rotacione a matiz para clarear ou escurecer sem perder intensidade
- **Regra:** Como cada matiz tem brilho percebido diferente (amarelo, ciano e magenta são claros; vermelho, verde e azul são escuros), clareie girando a matiz para 60°, 180° ou 300° e escureça para 0°, 120° ou 240°, em pequenas doses.
- **Quando usar:** Ao criar tons de cores claras como amarelo (gire para laranja ao escurecer) ou quando ajustar só a luminosidade deixa a cor apagada.
- **Quando não usar:** Não gire a matiz mais de 20–30°, ou a cor parecerá outra; pode-se combinar rotação com ajuste de luminosidade.
- **Exemplo certo:** Escala de amarelo cujos tons escuros caminham para o laranja, ficando quentes em vez de amarronzados.
- **Exemplo errado:** Girar 60° a matiz de um tom escuro e ele deixar de parecer a mesma cor.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 153–157 ("Use perceived brightness to your advantage").

### Regra 6 — Tinge os cinzas com temperatura
- **Regra:** Cinzas puros (saturação 0%) podem ganhar temperatura: saturar de leve com azul para frio ou com amarelo/laranja para quente, aumentando a saturação nos extremos.
- **Quando usar:** Para dar caráter à interface; intensidade fica a critério do projeto (leve ou forte).
- **Quando não usar:** Não é obrigatório; cinzas neutros continuam válidos. Se tingir, não deixe os extremos com a mesma saturação do meio, para não parecerem lavados.
- **Exemplo certo:** Escala de cinzas levemente azulada, com mais saturação nos tons claros e escuros.
- **Exemplo errado:** Cinzas azulados no meio da escala e cinzas puros nas pontas, gerando inconsistência.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 158–160 ("Greys don't have to be grey").

### Regra 7 — Cumpra contraste sem sacrificar a hierarquia
- **Regra:** Texto normal (< ~18px) precisa de contraste ≥ 4,5:1 e texto grande ≥ 3:1; quando texto branco sobre cor exigir fundo escuro demais, inverta o contraste (texto colorido escuro sobre fundo claro).
- **Quando usar:** Em qualquer par texto/fundo; para texto colorido secundário sobre painel colorido, prefira girar a matiz para um tom mais brilhante (ciano, magenta, amarelo) em vez de aproximar do branco.
- **Quando não usar:** Não aceite contraste baixo só porque "parece bonito"; não use branco sobre cor se isso fizer um elemento secundário roubar o foco da página.
- **Exemplo certo:** Selo com texto escuro da cor da marca sobre fundo bem claro; texto secundário deslocado para ciano em painel escuro.
- **Exemplo errado:** Botão secundário com fundo colorido tão escuro que chama mais atenção que a ação principal.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 162–165 ("Accessible doesn't have to mean ugly").

### Regra 8 — Nunca comunique só pela cor
- **Regra:** Use cor apenas como reforço de informação que a interface já transmite por outro meio (ícone, contraste claro/escuro, rótulo), nunca como único sinal.
- **Quando usar:** Métricas de alta/baixa, gráficos com várias séries, estados e tags.
- **Quando não usar:** Não dependa de distinguir vermelho de verde ou duas cores distintas em gráficos; prefira variação de contraste claro/escuro.
- **Exemplo certo:** Variação positiva/negativa indicada por ícone além da cor; linhas de gráfico diferenciadas por claridade.
- **Exemplo errado:** Cartões de métrica em que só o verde/vermelho diz se o número melhorou ou piorou.
- **Fonte:** refactoring-ui-md/capitulos/05-working-with-color.md, págs. 166–168 ("Don't rely on color alone").
