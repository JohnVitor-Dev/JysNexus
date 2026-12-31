# Processo, Escopo, Sistemas de Valores e Evolução

Regras consolidadas sobre como iniciar uma interface, trabalhar em ciclos, escolher personalidade, limitar decisões por sistemas e evoluir repertório visual.

- **Fontes:** `01-starting-from-scratch.md`, `09-leveling-up.md`

## PRO-01 — Comece pela funcionalidade, não pelo layout
- **Regra:** Projete primeiro uma funcionalidade concreta e só depois decida a casca do app (navegação, container, logo).
- **Quando usar:** No início de qualquer app ou tela nova, quando ainda não há informação suficiente para decidir a estrutura de navegação.
- **Quando não usar:** Não é para abandonar a navegação, apenas para adiá-la até ter algumas funcionalidades projetadas.
- **Certo:** Em reserva de voos, começar pelo formulário de busca (origem, destino, datas, botão) e depois definir a navegação.
- **Errado:** Começar decidindo se a navegação fica no topo ou na lateral, onde vai o logo e se o conteúdo é container ou largura total.
- **Fonte:** `01-starting-from-scratch.md` — Regra 1 ("Start with a feature, not a layout", pp. 8–10).

## PRO-02 — Detalhes ficam para depois
- **Regra:** Nas fases iniciais, ignore tipografia, sombras, ícones e cores; explore em baixa fidelidade e em escala de cinza antes de refinar.
- **Quando usar:** Ao explorar ideias de layout ou a primeira versão de uma funcionalidade.
- **Quando não usar:** Quando o objetivo já é refinar um conceito aprovado em alta fidelidade; serve para adiar, não para nunca decidir detalhes.
- **Certo:** Rascunhar ideias no papel com caneta grossa e, no primeiro refinamento, usar só espaçamento, contraste e tamanho em cinza.
- **Errado:** Discutir fonte, sombra e paleta já no primeiro esboço, ou investir tempo demais em wireframes descartáveis antes de construir.
- **Fonte:** `01-starting-from-scratch.md` — Regra 2 ("Detail comes later", pp. 12–14).

## PRO-03 — Trabalhe em ciclos, não projete tudo antes
- **Regra:** Projete uma versão simples da próxima funcionalidade, construa-a de verdade e itere nela antes de passar para a seguinte.
- **Quando usar:** Ao planejar features e casos extremos (listas longas, erros de formulário, eventos sobrepostos).
- **Quando não usar:** Não tente resolver cada caso extremo só na ferramenta de design e na imaginação; problemas reais aparecem em algo utilizável.
- **Certo:** Desenhar o básico de uma feature, implementá-la, corrigir problemas encontrados e só então desenhar a próxima.
- **Errado:** Tentar desenhar todas as funcionalidades e todos os casos extremos antes de escrever qualquer código.
- **Fonte:** `01-starting-from-scratch.md` — Regra 3 ("Don't design too much" / "Work in cycles", pp. 16–18).

## PRO-04 — Não prometa o que ainda não dá para construir
- **Regra:** Não inclua no design funcionalidades que ainda não está pronto para implementar; projete a menor versão útil e adie os "nice-to-have".
- **Quando usar:** Ao desenhar uma feature nova, assumindo que ela será mais difícil de construir do que parece.
- **Quando não usar:** Não corte o que é essencial e viável agora; a regra separa o básico do opcional.
- **Certo:** Lançar o sistema de comentários sem anexos e adicionar anexos depois.
- **Errado:** Incluir anexos desde o primeiro dia e, por não conseguir entregá-los, atrasar ou não lançar nem os comentários.
- **Fonte:** `01-starting-from-scratch.md` — Regra 4 ("Don't design too much" / "Be a pessimist", pp. 18–19).

## PRO-05 — Escolha uma personalidade explícita
- **Regra:** Defina a personalidade que o produto deve comunicar (seguro, profissional, divertido, elegante etc.) e traduza-a em fonte, cor, raio de borda e linguagem.
- **Quando usar:** Em todo projeto; sem intuição clara, observe sites usados pelo público-alvo, sem copiar concorrentes diretos.
- **Quando não usar:** Não use apenas "psicologia das cores" como regra rígida; o julgamento visual também conta.
- **Certo:** Banco com sans-serif neutra, azul, cantos retos e tom formal; app divertido com sans-serif arredondada, rosa, cantos bem arredondados e tom casual.
- **Errado:** Misturar cantos retos e arredondados na mesma interface ou copiar o visual de um concorrente direto.
- **Fonte:** `01-starting-from-scratch.md` — Regra 5 ("Choose a personality", pp. 20–26).

## PRO-06 — Defina sistemas de valores antes de decidir
- **Regra:** Em vez de escolher em um pool ilimitado a cada decisão, defina um conjunto restrito de opções (ex.: 8–10 tons, escala tipográfica) e escolha apenas dentro dele.
- **Quando usar:** Em qualquer decisão visual repetitiva (tamanho de fonte, espaçamento, cor, sombra, raio, largura, opacidade).
- **Quando não usar:** Não é preciso definir todos os sistemas de antemão; crie-os conforme as decisões aparecem.
- **Certo:** Escolher tamanho de ícone entre 12, 16, 24 e 32px.
- **Errado:** Ajustar fonte de 1 em 1px, testar opacidade de sombra em 10% ou 15%, ou abrir o seletor de cor a cada novo tom.
- **Fonte:** `01-starting-from-scratch.md` — Regra 7 ("Limit your choices" / "Define systems in advance", pp. 28–32).

## PRO-07 — Decida por eliminação dentro da escala
- **Regra:** Com um conjunto restrito de opções, escolha um palpite e compare com os valores vizinhos; se os extremos parecem ruins, o do meio é a escolha.
- **Quando usar:** Ao escolher um valor de um sistema já definido (ex.: tamanho de ícone ou espaçamento).
- **Quando não usar:** Quando ainda não existe sistema definido; primeiro monte uma escala com opções visualmente distintas.
- **Certo:** Testar 16px contra 12px e 24px; se os extremos ficam ruins, escolher 16px.
- **Errado:** Testar dezenas de valores próximos sem escala definida e não distinguir qual é melhor.
- **Fonte:** `01-starting-from-scratch.md` — Regra 8 ("Designing by process of elimination", pp. 30–31).

## PRO-08 — Estude decisões não intuitivas em referências
- **Regra:** Ao analisar um design admirado, identifique escolhas que você não teria tomado e entenda por que funcionam, incorporando a ideia ao repertório.
- **Quando usar:** Ao revisar referências, concorrentes ou telas admiradas para ampliar repertório (ex.: botão dentro de input, duas cores no título).
- **Quando não usar:** Não copie aparência sem entender o contexto; extraia a intenção, não o visual de outra marca.
- **Certo:** Anotar "o botão fica dentro do input em vez de ao lado" e avaliar se resolve um problema real no projeto.
- **Errado:** Apenas admirar a tela sem registrar nenhuma decisão concreta reaplicável.
- **Fonte:** `09-leveling-up.md` — Regra 1 ("Look for decisions you wouldn't have made", pp. 250–251).

## PRO-09 — Reconstrua interfaces sem inspecionar o código
- **Regra:** Em estudo deliberado, recrie de memória e sem ferramentas de desenvolvedor um design admirado para revelar os detalhes de acabamento pelas diferenças.
- **Quando usar:** Para praticar percepção de ajustes finos (entrelinha reduzida em títulos, letter-spacing em caixa alta, sombras combinadas).
- **Quando não usar:** Não use para copiar produto de terceiros em trabalho comercial; não substitui testes com usuários nem requisitos do projeto.
- **Certo:** Recriar uma tela pela observação e comparar com a original para entender o polimento.
- **Errado:** Abrir devtools e copiar valores de CSS sem perceber o motivo de cada escolha.
- **Fonte:** `09-leveling-up.md` — Regra 2 ("Rebuild your favorite interfaces", pp. 251–252).

## PRO-10 — Registre truques concretos de acabamento
- **Regra:** Transforme cada descoberta visual em um truque nomeado e reaplicável (ex.: reduzir line-height em títulos, abrir letter-spacing em maiúsculas, combinar múltiplas sombras).
- **Quando usar:** Ao notar diferenças de acabamento ou documentar aprendizados para projetos futuros.
- **Quando não usar:** Não aplique cegamente quando o truque não se adequar ao contexto tipográfico/visual.
- **Certo:** Anotar "títulos com line-height menor que o corpo" e testar no design system.
- **Errado:** Guardar apenas a impressão genérica "a referência é mais bonita".
- **Fonte:** `09-leveling-up.md` — Regra 3 (p. 252).
