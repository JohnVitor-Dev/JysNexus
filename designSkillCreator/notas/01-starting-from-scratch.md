# Notas — 01-starting-from-scratch.md

> Fonte: refactoring-ui-md/capitulos/01-starting-from-scratch.md

## Regras

### Regra 1 — Comece pela funcionalidade, não pelo layout
- **Regra:** Projete primeiro uma funcionalidade concreta e só depois decida a casca do app (navegação, container, logo).
- **Quando usar:** No início de qualquer app ou tela nova, quando ainda não há informação suficiente para decidir a estrutura de navegação.
- **Quando não usar:** Não é uma regra para abandonar a navegação, apenas para adiá-la até ter algumas funcionalidades projetadas.
- **Exemplo certo:** No serviço de reserva de voos, começar pelo formulário de busca (origem, destino, datas, botão) e só depois definir a navegação.
- **Exemplo errado:** Começar decidindo se a navegação fica no topo ou na lateral, onde vai o logo e se o conteúdo é container ou largura total.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Start with a feature, not a layout", páginas 8-10.

### Regra 2 — Detalhes ficam para depois
- **Regra:** Nas fases iniciais, ignore tipografia, sombras, ícones e cores; explore em baixa fidelidade e em escala de cinza antes de refinar.
- **Quando usar:** Ao explorar ideias de layout ou a primeira versão de uma funcionalidade.
- **Quando não usar:** Quando o objetivo já é refinar um conceito aprovado em alta fidelidade; a regra serve para adiar, não para nunca decidir detalhes.
- **Exemplo certo:** Rascunhar ideias no papel com caneta grossa e, no primeiro refinamento, usar só espaçamento, contraste e tamanho em cinza.
- **Exemplo errado:** Já no primeiro esboço discutir fonte, sombra e paleta; ou investir tempo demais em wireframes descartáveis antes de construir.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Detail comes later", páginas 12-14.

### Regra 3 — Trabalhe em ciclos, não projete tudo antes
- **Regra:** Projete uma versão simples da próxima funcionalidade, construa-a de verdade e itere nela antes de passar para a seguinte.
- **Quando usar:** Ao planejar features e casos extremos (listas com 2000 itens, erros de formulário, eventos sobrepostos).
- **Quando não usar:** Não tente resolver cada caso extremo só na ferramenta de design e na imaginação; problemas reais são mais fáceis de corrigir em algo utilizável.
- **Exemplo certo:** Desenhar o básico de uma feature, implementá-la, corrigir os problemas encontrados e só então voltar ao modo design para a próxima.
- **Exemplo errado:** Tentar desenhar todas as funcionalidades e todos os casos extremos do app antes de escrever qualquer código.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Don't design too much", subseção "Work in cycles", páginas 16-18.

### Regra 4 — Não prometa o que ainda não dá para construir
- **Regra:** Não inclua no design funcionalidades que você não está pronto para implementar; projete a menor versão útil e adie os "nice-to-have".
- **Quando usar:** Ao desenhar uma feature nova, assumindo que ela será mais difícil de construir do que parece.
- **Quando não usar:** Não vale para cortar algo que é essencial e viável agora; a regra é para separar o básico do opcional.
- **Exemplo certo:** Lançar o sistema de comentários sem anexos e adicionar anexos depois.
- **Exemplo errado:** Incluir uma seção de anexos no design desde o primeiro dia e, por não conseguir entregá-la, não lançar nem os comentários.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Don't design too much", subseção "Be a pessimist", páginas 18-19.

### Regra 5 — Escolha uma personalidade explícita
- **Regra:** Defina a personalidade que o produto deve comunicar (seguro, profissional, divertido, elegante etc.) e traduza-a em fonte, cor, raio de borda e linguagem.
- **Quando usar:** Em todo projeto; quando não houver intuição clara, observe sites usados pelo público que se quer alcançar, sem copiar concorrentes diretos.
- **Quando não usar:** Não use apenas "psicologia das cores" como regra rígida; ela ajuda a explicar a escolha, mas o julgamento visual também conta.
- **Exemplo certo:** Site de banco com sans serif neutra, azul, cantos retos e tom mais formal; app divertido com sans serif arredondada, rosa, cantos bem arredondados e linguagem casual.
- **Exemplo errado:** Misturar cantos retos e arredondados na mesma interface; ou copiar o visual de um concorrente direto e parecer uma versão pior dele.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Choose a personality", páginas 20-26.

### Regra 6 — Mantenha a personalidade consistente
- **Regra:** Escolha um padrão (por exemplo, raio de borda e tom de voz) e mantenha-o em toda a interface.
- **Quando usar:** Ao aplicar decisões de personalidade em componentes e telas diferentes.
- **Quando não usar:** Não há justificativa no texto para variar o padrão visual sem necessidade; a exceção fica por conta de elementos que pedem outro tratamento, não mencionada no capítulo.
- **Exemplo certo:** Todo o produto usa um único estilo de cantos e um tom de linguagem coerente.
- **Exemplo errado:** Alguns cards com cantos arredondados e outros quadrados na mesma tela; texto formal e informal misturados sem critério.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Choose a personality", subseções "Border radius" e "Language", páginas 25-26.

### Regra 7 — Defina sistemas de valores antes de decidir
- **Regra:** Em vez de escolher em um pool ilimitado a cada decisão, defina antes um conjunto restrito de opções (ex.: 8-10 tons de azul, escala tipográfica) e escolha apenas dentro dele.
- **Quando usar:** Para qualquer decisão visual repetitiva (tamanho de fonte, espaçamento, cor, sombra, raio, largura, opacidade).
- **Quando não usar:** Não é preciso definir todos os sistemas de antemão; adote uma mentalidade sistemática e crie sistemas conforme as decisões aparecem.
- **Exemplo certo:** Escolher o tamanho de um ícone entre 12, 16, 24 e 32px, testando o palpite e os vizinhos na escala.
- **Exemplo errado:** Ajustar a fonte de 1 em 1px, testar opacidade de sombra em 10% ou 15%, ou abrir o seletor de cor para cada novo tom.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Limit your choices", subseções "Define systems in advance" e "Systematize everything", páginas 28-32.

### Regra 8 — Decida por eliminação dentro da escala
- **Regra:** Com um conjunto restrito de opções, escolha um palpite e compare com os valores vizinhos; se os extremos parecem ruins, o do meio é a escolha.
- **Quando usar:** Ao escolher um valor de um sistema já definido, como tamanho de ícone ou espaçamento.
- **Quando não usar:** Quando ainda não existe sistema definido; nesse caso, primeiro monte uma escala com opções visualmente distintas.
- **Exemplo certo:** Testar 16px contra 12px e 24px; se os extremos ficam evidentemente ruins, ficar com 16px.
- **Exemplo errado:** Testar dezenas de valores próximos sem escala definida e não conseguir distinguir qual é melhor.
- **Fonte:** refactoring-ui-md/capitulos/01-starting-from-scratch.md, seção "Limit your choices", subseção "Designing by process of elimination", páginas 30-31.
