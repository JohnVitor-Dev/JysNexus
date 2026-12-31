# Reconhecimento, Eficiência, Ajuda e Estados Vazios

Regras consolidadas sobre reconhecimento em vez de recordação, flexibilidade e aceleradores, ajuda proativa e reativa, documentação e estados vazios.

- **Fontes:** `6.md`, `7.md`, `10.md`, `08-finishing-touches.md` (R4), `ten-usability-heuristics.md` (H6, H7, H10)

## Reconhecimento em vez de Recordação

### REC-01 — Prefira reconhecimento a recordação na interface e no conteúdo
- **Regra:** Torne opções, comandos, elementos e informações relevantes visíveis e clicáveis (botões, menus, manipulação direta) em vez de exigir que o usuário memorize nomes, sintaxes ou dados entre telas.
- **Quando usar:** Menus, formulários, comandos pouco frequentes e tarefas que comparam ou transportam informação.
- **Quando não usar:** Entrada que não pode ser listada (ex.: senha, texto livre) ou ferramentas CLI/avançadas cujo produto é texto/automação; evite sobrecarregar a tela.
- **Certo:** Opção "Tachado" visível no menu; perguntar "Lisboa é a capital de Portugal?" em vez de exigir lembrança livre.
- **Errado:** Pedir ao usuário que digite de memória um comando ou código visto na tela anterior.
- **Fonte:** `6.md` — Regras 1, 2 e 7; `ten-usability-heuristics.md` — H6.

### REC-02 — Rotule ícones ao menos no início
- **Regra:** Acompanhe ícones de rótulos textuais quando o significado não for universal, ao menos nas primeiras utilizações.
- **Quando usar:** Ícones abstratos, ambíguos ou vistos pela primeira vez.
- **Quando não usar:** Ícones universais consolidados em interfaces densas ou após aprendizado consolidado.
- **Certo:** Botões com ícone e texto ao lado nas primeiras visitas.
- **Errado:** App com botões só de ícone abstrato sem rótulo (ex.: app da Volvo).
- **Fonte:** `6.md` — Regra 3 ("Visible, Intuitive Chrome").

### REC-03 — Ofereça histórico, itens recentes e sugestões de busca
- **Regra:** Exiba itens/buscas recentes e salvos para retomada de tarefas e ofereça sugestões em tempo real para transformar formulação de consulta em reconhecimento.
- **Quando usar:** E-commerce, editores, apps com tarefas interrompidas e campos de busca/filtro.
- **Quando não usar:** Quando o histórico expõe dados sensíveis sem controle de privacidade, polui uso único/pontual ou quando sugestões podem induzir a erro.
- **Certo:** Home com itens vistos recentemente; busca com autocomplete clicável.
- **Errado:** Obrigar o usuário a lembrar nome exato de produto ou busca antiga.
- **Fonte:** `6.md` — Regras 4 e 5.

## Flexibilidade e Eficiência

### EFI-01 — Ofereça caminhos guiados e rápidos sem esconder o padrão
- **Regra:** Mantenha método guiado e evidente para iniciantes e adicione caminho rápido secundário para experientes; evite assistentes obrigatórios em ações repetidas.
- **Quando usar:** Fluxos frequentes com públicos de experiência variada.
- **Quando não usar:** Público homogêneo de uso único; operações destrutivas ou raras ainda pedem confirmação passo a passo.
- **Certo:** Ação rotulada no menu com atalho exibido ao lado; assistente inicial que pode ser pulado nas próximas vezes.
- **Errado:** Ação disponível só por atalho de teclado oculto; forçar tutorial de 6 telas a cada repetição.
- **Fonte:** `7.md` — Regras 1 e 2; `ten-usability-heuristics.md` — H7.

### EFI-02 — Permita múltiplos métodos sem duplicar o mesmo comando
- **Regra:** Estruture a tarefa para aceitar métodos diferentes conforme preferência e esforço, mas evite duplicar a mesma função/comando em vários locais com nomes diferentes.
- **Quando usar:** Tarefas previsíveis e repetitivas com alternativas simples e avançadas (ex.: colar lista vs mala direta).
- **Quando não usar:** Dois caminhos com contextos distintos que não competem entre si (menu + atalho) são aceitáveis.
- **Certo:** Um comando em um único menu com atalho indicado nele.
- **Errado:** Botão "Exportar" repetido na barra, menu lateral e menu de contexto com nomes distintos.
- **Fonte:** `7.md` — Regras 3 e 4 ("Multiple Methods to Accomplish the Same Task").

### EFI-03 — Trate personalização como apoio e prefira opções simples
- **Regra:** Ofereça customização sem depender dela para o uso básico; prefira lembrar parâmetros (filtros, ordenação) ou personalizar por papel em vez de automação opaca.
- **Quando usar:** Ferramentas avançadas ou corporativas com papéis definidos e parâmetros repetidos.
- **Quando não usar:** Produtos simples ou personalização automática propensa a erros/surpresas.
- **Certo:** Planilha que lembra última ordenação; workspaces opcionais mantendo layout padrão utilizável.
- **Errado:** Sistema que muda o layout sozinho sem explicação ou exige configurar painel antes do uso.
- **Fonte:** `7.md` — Regras 5 e 6.

### EFI-04 — Torne aceleradores descobríveis e ofereça ações em lote
- **Regra:** Revele aceleradores (atalhos, gestos) discretamente junto ao comando e ofereça seleção múltipla/macros para tarefas repetitivas.
- **Quando usar:** Ações frequentes e sequências repetitivas previsíveis sobre vários itens.
- **Quando não usar:** Tarefas raras ou de alto risco que exigem ação e confirmação individual.
- **Certo:** Tooltip discreto com atalho no hover; tabela com seleção múltipla e ação em lote.
- **Errado:** Gesto oculto nunca apresentado; obrigar abrir e repetir cliques em cada registro diariamente.
- **Fonte:** `7.md` — Regras 7 e 8 ("Accelerators Improve Repetitious Usage").

## Ajuda, Documentação e Estados Vazios

### AJU-01 — Priorize ajuda contextual (pull) curta e dispensável
- **Regra:** Prefira dicas contextuais acionadas pela tarefa atual em vez de tutoriais gerais/push; mantenha ajuda proativa curta, orientada à ação e sempre descartável/reacessável.
- **Quando usar:** Ao introduzir recursos, gestos ou fluxos que o usuário ainda não domina.
- **Quando não usar:** Não explique comandos óbvios (ensina a ignorar ajuda); não interrompa o fluxo com overlay obrigatório sem saída nem link posterior.
- **Certo:** Dica breve na página onde o gesto existe ("Selecione uma linha para continuar"); tour inicial com "Pular" e acesso futuro no menu Ajuda.
- **Errado:** Tour obrigatório a cada login explicando onde clicar em "Novo evento".
- **Fonte:** `10.md` — Regras 1, 2 e 3; `6.md` — Regra 6; `ten-usability-heuristics.md` — H10.

### AJU-02 — Faça documentação reativa completa, escaneável, multimodal e pesquisável
- **Regra:** Em bases de suporte, forneça instruções detalhadas (não só visões gerais), estruturadas em blocos/listas escaneáveis, com texto mesmo havendo vídeo/imagem, busca funcional com destaque e categorização por tema/relevância.
- **Quando usar:** FAQs, manuais e documentação técnica procurada por quem precisa resolver um problema.
- **Quando não usar:** Não compense interface confusa com manual enorme; não crie categorias/destaques em conteúdo mínimo.
- **Certo:** Títulos claros, listas numeradas, vídeo legendado apoiando o passo a passo em texto, busca que destaca o termo e tópicos agrupados.
- **Errado:** Suporte apenas em vídeo sem texto; dezenas de artigos numa única rolagem sem busca nem títulos.
- **Fonte:** `10.md` — Regras 4, 5, 6, 7 e 8; `ten-usability-heuristics.md` — H10.

### AJU-03 — Trate o estado vazio como parte do produto
- **Regra:** Em telas que dependem de conteúdo do usuário, use imagem/ilustração para chamar atenção, destaque a chamada para ação e oculte abas, filtros e controles sem função enquanto estiver vazio.
- **Quando usar:** Primeiro uso de um produto ou recurso que começa sem conteúdo.
- **Quando não usar:** Não se aplica a telas já populadas (a orientação vale para estados vazios dependentes de conteúdo gerado pelo usuário).
- **Certo:** Estado vazio com ilustração, CTA clara e sem filtros inúteis.
- **Errado:** Tela vazia com abas e filtros visíveis que não fazem nada até haver conteúdo.
- **Fonte:** `08-finishing-touches.md` — Regra 4 ("Don’t overlook empty states", pp. 234–236).
