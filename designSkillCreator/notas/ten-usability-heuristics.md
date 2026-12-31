# Notas — ten-usability-heuristics.md

> Fonte: referencias/ten-usability-heuristics.md

## Regras

### Regra 1 — Visibilidade do status
- **Regra:** O sistema deve manter o usuário informado sobre o que está acontecendo, com feedback adequado e em tempo razoável.
- **Quando usar:** Em toda ação com consequência — envios, carregamentos, processamentos, salvamentos e mudanças de estado.
- **Quando não usar:** Não há exceção: nenhuma ação com consequência deve ocorrer sem informar o usuário.
- **Exemplo certo:** Um indicador "You Are Here" no mapa do shopping mostra onde a pessoa está para orientar o próximo passo; ao salvar, o app mostra progresso imediato e confirmação.
- **Exemplo errado:** Clicar em "Enviar" e nada mudar na tela até a conclusão, sem feedback nem confirmação.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "1: Visibility of System Status" e Tips.

### Regra 2 — Linguagem do usuário
- **Regra:** Fale a língua do usuário, com termos e conceitos conhecidos, e siga convenções do mundo real em ordem natural e lógica.
- **Quando usar:** Em rótulos, mensagens, ícones e organização de informações voltados a usuários leigos no domínio.
- **Quando não usar:** Em interfaces para público expert que já domina o jargão técnico e o espera; mesmo aí, não presuma que seu vocabulário é o dele.
- **Exemplo certo:** Controles do fogão dispostos conforme a posição das bocas, mapeando naturalmente controle e resultado.
- **Exemplo errado:** Botão de salvar rotulado com termo interno do time que o usuário precisa procurar no dicionário.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "2: Match Between the System and the Real World".

### Regra 3 — Controle e liberdade do usuário
- **Regra:** Ofereça uma saída claramente marcada para o usuário abandonar uma ação indesejada sem passar por um processo longo.
- **Quando usar:** Em fluxos com múltiplas etapas, ações destrutivas ou editáveis, formulários e modais.
- **Quando não usar:** Não esconda nem deixe a saída ambígua; mesmo fluxos simples devem permitir cancelar/desfazer quando aplicável.
- **Exemplo certo:** Suporte a desfazer/refazer e botão "Cancelar" visível e descoberto no meio de um fluxo.
- **Exemplo errado:** Só permitir sair de um assistente concluindo todas as etapas ou fechando o app.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "3: User Control and Freedom" e Tips.

### Regra 4 — Consistência e padrões
- **Regra:** Mantenha consistência interna no produto e externa com convenções da plataforma e do setor, para o usuário não ter que aprender significados novos.
- **Quando usar:** Na criação de padrões de interação, nomes e aparência em produtos únicos ou famílias de produtos.
- **Quando não usar:** Não há justificativa para inconsistência gratuita; desvios só valem quando uma convenção clara do setor se aplica.
- **Exemplo certo:** Recepções de hotel sempre na entrada do prédio, como o usuário espera; o mesmo ícone e rótulo para a mesma ação em todo o app.
- **Exemplo errado:** "Excluir" em uma tela, "Remover" em outra e um ícone diferente para a mesma ação.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "4: Consistency and Standards" e Tips.

### Regra 5 — Prevenção de erros
- **Regra:** Prefira evitar o erro antes que aconteça: elimine condições propensas a erro ou confirme com o usuário antes de concluir a ação.
- **Quando usar:** Em ações de alto custo ou irreversíveis, campos com formatos restritos e decisões que dependem de memória.
- **Quando não usar:** Não use confirmação para tudo (cria fadiga); priorize erros de alto custo, depois pequenas frustrações.
- **Exemplo certo:** Guardrails em estradas sinuosas impedindo a queda; campo de data com máscara e validação, e confirmação antes de apagar dados.
- **Exemplo errado:** Aceitar silenciosamente um dado inválido e só avisar depois de uma operação destrutiva concluída.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "5: Error Prevention" e Tips.

### Regra 6 — Reconhecer em vez de lembrar
- **Regra:** Torne visíveis elementos, ações e opções para que o usuário reconheça a informação em vez de memorizá-la entre partes da interface.
- **Quando usar:** Em formulários, menus, seleção de itens e qualquer tarefa que exija comparar ou transportar informações de uma tela para outra.
- **Quando não usar:** Não sirva de desculpa para sobrecarregar a tela; leve ajuda em contexto em vez de tutorial longo para memorizar.
- **Exemplo certo:** Perguntar "Lisboa é a capital de Portugal?" em vez de "Qual é a capital de Portugal?".
- **Exemplo errado:** Pedir ao usuário que digite de memória um código de item que ele acabou de ver na tela anterior.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "6: Recognition Rather than Recall" e Tips.

### Regra 7 — Flexibilidade e eficiência
- **Regra:** Ofereça atalhos e formas alternativas de realizar ações frequentes, visíveis aos especialistas e discretos para novatos.
- **Quando usar:** Em tarefas repetitivas, fluxos usados com frequência e produtos com perfis variados de experiência.
- **Quando não usar:** Não substitua o caminho padrão pelo atalho; novatos precisam concluir a tarefa sem conhecê-los.
- **Exemplo certo:** Rotas normais no mapa com atalhos que moradores conhecem; atalhos de teclado e personalização de ações frequentes.
- **Exemplo errado:** Exigir que o usuário decore um atalho de teclado para conseguir executar uma tarefa básica.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "7: Flexibility and Efficiency of Use" e Tips.

### Regra 8 — Design estético e minimalista
- **Regra:** Remova da interface informação e elementos irrelevantes ou raramente necessários, pois competem com o conteúdo principal e reduzem sua visibilidade.
- **Quando usar:** Ao priorizar conteúdo, funcionalidades e elementos visuais em torno do objetivo primário do usuário.
- **Quando não usar:** Isso não exige design "flat"; não corte informação necessária à tarefa só para parecer minimalista.
- **Exemplo certo:** Um bule simples e funcional, com conteúdo e visual focados no essencial e sem distrações.
- **Exemplo errado:** Bule ornamentado com alça desconfortável e bico difícil de lavar; tela coberta de banners irrelevantes.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "8: Aesthetic and Minimalist Design" e Tips.

### Regra 9 — Reconhecer, diagnosticar e recuperar de erros
- **Regra:** Mensagens de erro devem usar linguagem clara (sem códigos), indicar o problema com precisão e sugerir uma solução construtiva, com destaque visual que facilite a percepção.
- **Quando usar:** Sempre que o sistema detectar erro ou impedir a conclusão de uma ação do usuário.
- **Quando não usar:** Não exponha códigos ou jargão técnico ao usuário final nem use apenas cor sem texto explicativo.
- **Exemplo certo:** "Endereço de e-mail inválido. Verifique se há @ e ponto." em vermelho e negrito, com atalho para corrigir.
- **Exemplo errado:** Exibir apenas "Erro 0x80070005" em texto cinza comum sem orientação de correção.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "9: Help Users Recognize, Diagnose, and Recover from Errors" e Tips.

### Regra 10 — Ajuda e documentação
- **Regra:** Idealmente o sistema dispensa explicação; quando precisar de ajuda, forneça documentação concisa, pesquisável, focada na tarefa e com passos concretos.
- **Quando usar:** Em funções incomuns, fluxos complexos e momentos em que o usuário pode precisar de orientação imediata.
- **Quando não usar:** Não use documentação para compensar uma interface confusa; a própria interface deve ser autoexplicativa.
- **Exemplo certo:** Quiosque informativo no aeroporto que resolve o problema do cliente no contexto; ajuda com busca e passos numerados junto ao campo.
- **Exemplo errado:** Manual extenso e genérico enterrado em um menu distante, sem busca nem relação com a tarefa atual.
- **Fonte:** referencias/ten-usability-heuristics.md, seção "10: Help and Documentation" e Tips.
