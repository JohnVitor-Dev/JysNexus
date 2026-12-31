# Notas — 07-working-with-images.md

> Fonte: refactoring-ui-md/capitulos/07-working-with-images.md

## Regras

### Regra 1 — Use fotos boas desde o início
- **Regra:** Designs que dependem de fotografia devem usar fotos profissionais ou banco de imagens de alta qualidade desde o começo, nunca placeholders improvisados.
- **Quando usar:** Sempre que o layout depender de fotografia real (hero, galeria, produto).
- **Quando não usar:** Quando não há imagem fotográfica no design (UI puramente tipográfica/ícone).
- **Exemplo certo:** Contratar fotógrafo para fotos específicas ou usar banco de imagens decente (inclusive gratuito) já na primeira versão.
- **Exemplo errado:** Montar o layout com placeholder e planejar trocar depois por fotos de celular; o resultado final nunca corresponde ao planejado.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 200–201, seção "Use good photos".

### Regra 2 — Reduza o contraste da imagem de fundo para texto legível
- **Regra:** Texto sobre imagem exige contraste consistente; se a foto tem áreas claras e escuras, reduza sua dinâmica antes de escolher a cor do texto.
- **Quando usar:** Texto sobre foto ou imagem de fundo com variação grande de luminosidade.
- **Quando não usar:** Imagem de fundo já uniforme ou texto fora da imagem (fundo sólido).
- **Exemplo certo:** Escurecer ou clarear a imagem (overlay, menor contraste, colorização ou leve text shadow) para que a cor do texto funcione em toda a área.
- **Exemplo errado:** Colocar texto branco direto sobre foto com áreas claras e escuras e trocar a cor do texto tentando resolver; o problema é a imagem.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 202–203, seção "Text needs consistent contrast".

### Regra 3 — Use overlay semitransparente para ajustar contraste
- **Regra:** Adicione um overlay semitransparente sobre a imagem: preto suaviza áreas claras para texto claro; branco clareia áreas escuras para texto escuro.
- **Quando usar:** Precisa de contraste geral rápido e aceita escurecer/clarear a imagem inteira.
- **Quando não usar:** Quando a imagem não pode ser alterada globalmente nem perder suas cores.
- **Exemplo certo:** Camada preta semitransparente sobre a foto com título branco.
- **Exemplo errado:** Usar overlay opaco que apaga a foto, ou esperar que um overlay de cor contrária resolva sem ajuste fino.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 203–204, seção "Add an overlay".

### Regra 4 — Reduza o contraste da própria imagem e compense o brilho
- **Regra:** Se precisar de mais controle que o overlay, reduza o contraste da imagem e ajuste o brilho para compensar a mudança de tom percebida.
- **Quando usar:** Contraste problemático localizado em que o overlay global não basta.
- **Quando não usar:** Quando a imagem é o elemento principal e precisa manter contraste máximo.
- **Exemplo certo:** Diminuir contraste e clarear/escurecer levemente a imagem para o texto continuar legível sem parecer lavado.
- **Exemplo errado:** Reduzir o contraste e não ajustar o brilho, deixando a imagem inteira artificialmente clara ou escura.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 204, seção "Lower the image contrast".

### Regra 5 — Colorize a imagem com uma cor única
- **Regra:** Para destacar texto e harmonizar com a identidade visual, colorize a imagem reduzindo contraste, dessaturando e aplicando preenchimento sólido em modo multiply.
- **Quando usar:** Fundo de imagem que deve pairar com a paleta da marca e sustentar texto legível.
- **Quando não usar:** Quando a cor original da foto é essencial (produto, retrato, conteúdo editorial).
- **Exemplo certo:** Foto dessaturada + preenchimento da cor da marca em multiply, com texto legível por cima.
- **Exemplo errado:** Aplicar cor diretamente sobre a imagem sem dessaturar nem reduzir contraste, criando resultado sujo e ilegível.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 205, seção "Colorize the image".

### Regra 6 — Prefira text shadow suave a sombra dura
- **Regra:** Para preservar a dinâmica da foto, use text shadow com blur grande e sem deslocamento, parecendo um brilho sutil, e reduza um pouco o contraste geral da imagem.
- **Quando usar:** Quando quer manter mais variação na imagem e reforçar contraste só onde o texto está.
- **Quando não usar:** Quando não há texto sobre imagem ou quando a sombra marcada compromete a estética.
- **Exemplo certo:** Texto com sombra difusa, sem offset, sobre imagem levemente rebaixada em contraste.
- **Exemplo errado:** Sombra deslocada e dura (efeito "relevo") que parece artificial e não ajuda a leitura nas áreas claras.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 206, seção "Add a text shadow".

### Regra 7 — Não amplie ícones além do tamanho pretendido
- **Regra:** Ícones desenhados para 16–24 px não devem ser ampliados 3–4x; se precisar preencher área maior, coloque o ícone em uma forma com fundo.
- **Quando usar:** Seções que pedem ícones grandes (ex.: "features") a partir de um conjunto pequeno.
- **Quando não usar:** Quando existe um conjunto de ícones desenhado para o tamanho grande desejado.
- **Exemplo certo:** Ícone pequeno dentro de um círculo/quadrado colorido que ocupa o espaço maior.
- **Exemplo errado:** Puxar um SVG de 16 px para 96 px, deixando-o "gordo" e sem detalhe.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 208–209, seção "Don't scale up icons".

### Regra 8 — Não reduza screenshots detalhados
- **Regra:** Não encolha uma captura de tela cheia para caber em espaço pequeno; capture em viewport menor, recorte parte da tela ou desenhe uma versão simplificada.
- **Quando usar:** Screenshot de app exibido em card ou seção pequena.
- **Quando não usar:** Quando o screenshot será exibido em tamanho próximo ao original.
- **Exemplo certo:** Captura do layout tablet, recorte de uma parte da UI ou mock simplificado com textos em linhas.
- **Exemplo errado:** Reduzir uma captura desktop em 70%, transformando texto de 16 px em ilegível 4 px.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 210–212, seção "Don't scale down screenshots".

### Regra 9 — Não reduza ícones; redesenhe o simplificado
- **Regra:** Ícones feitos para tamanhos grandes ficam borrados/irregulares ao encolher; redesenhe uma versão simplificada no tamanho-alvo.
- **Quando usar:** Favicons, logos ou ícones grandes usados em tamanhos pequenos.
- **Quando não usar:** Quando o ícone foi originalmente desenhado para esse tamanho menor.
- **Exemplo certo:** Logo redesenhado de forma simplificada em 16 px para o favicon.
- **Exemplo errado:** Encolher um logo de 128 px para 16 px e aceitar o resultado "papa" gerado pelo navegador.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 212–213, seção "Don't scale down icons, either".

### Regra 10 — Controle forma e tamanho de imagens do usuário
- **Regra:** Exiba imagens enviadas por usuários dentro de contêineres de proporção fixa, centralizadas e recortadas (ex.: `background-size: cover`), em vez de respeitar a proporção original.
- **Quando usar:** Listagens, avatares, cards ou qualquer tela com muitas imagens enviadas por usuários.
- **Quando não usar:** Quando a imagem inteira precisa ser visível sem corte (ex.: documento, foto de produto).
- **Exemplo certo:** Cards quadrados com imagem centralizada e cortada para preencher o contêiner.
- **Exemplo errado:** Deixar cada imagem ditar sua própria altura/proporção e bagunçar o layout da grade.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 214–215, seção "Control the shape and size".

### Regra 11 — Evite que a imagem se funda ao fundo com sombra interna
- **Regra:** Quando a imagem do usuário tem cor de fundo parecida com a da UI, use uma sombra interna sutil (ou borda interna semitransparente) em vez de uma borda comum.
- **Quando usar:** Imagens de usuário com fundo claro/uniforme sobre superfícies de cor semelhante.
- **Quando não usar:** Quando já existe contraste suficiente ou a imagem precisa de recorte/contraste próprio.
- **Exemplo certo:** `box-shadow` interna leve delimitando a imagem sem competir com suas cores.
- **Exemplo errado:** Borda sólida que briga com as cores da imagem ou nenhum tratamento, fazendo a imagem perder a forma no fundo.
- **Fonte:** refactoring-ui-md/capitulos/07-working-with-images.md, p. 216–217, seção "Prevent background bleed".
