# Consistência, Padrões e Convenções

Regras consolidadas sobre consistência interna e externa, design system, distinção visual, previsibilidade de layout, padronização de entrada, revisão contínua e quando quebrar convenções.

- **Fontes:** `01-starting-from-scratch.md` (R6), `08-finishing-touches.md` (R1, R6), `4.md`, `ten-usability-heuristics.md` (H4)

## CON-01 — Mantenha consistência interna e personalidade coerente
- **Regra:** Use os mesmos padrões visuais, de interação, raio de borda, tom de voz, ordem de menus e posição de botões em todo o produto ou suíte.
- **Quando usar:** Sempre que houver mais de uma tela, módulo ou app da mesma marca compartilhando funções parecidas.
- **Quando não usar:** Não force identidade idêntica entre produtos/tarefas com contextos realmente distintos.
- **Certo:** Cor primária aplicada a todos os botões primários, botão primário sempre à direita nos modais e um único estilo de cantos na interface.
- **Errado:** Um modal com botão primário à direita e outro à esquerda; cards arredondados misturados com quadrados sem critério.
- **Fonte:** `4.md` — Regra 1 ("Internal Consistency"); `01-starting-from-scratch.md` — Regra 6 (pp. 25–26); `ten-usability-heuristics.md` — H4.

## CON-02 — Siga convenções externas da plataforma, web e setor
- **Regra:** Alinhe navegação, busca, carrinho, conta, ícones comuns (ex.: lupa para busca) e padrões de interação às expectativas trazidas de outros sites e apps.
- **Quando usar:** Em elementos e fluxos padronizados.
- **Quando não usar:** Quando o público ou domínio tem particularidades reais que justificam adaptação.
- **Certo:** Busca proeminente, acesso à conta e carrinho em posições esperadas.
- **Errado:** Esconder navegação principal atrás de ícone que abre modal em desktop, fazendo usuários fechá-lo como propaganda.
- **Fonte:** `4.md` — Regra 2 ("External Consistency" e "Visual"); `ten-usability-heuristics.md` — H4.

## CON-03 — Trate o design system como fonte única de verdade
- **Regra:** Documente componentes, exemplos e diretrizes de uso em um design system para que novas funcionalidades reutilizem padrões existentes.
- **Quando usar:** Produtos com várias telas, equipes ou família de apps.
- **Quando não usar:** Projetos muito pequenos e estáveis ainda precisam de referência mínima; o design system não substitui revisão de uso.
- **Certo:** Catálogo compartilhado com exemplos, código e orientações por componente.
- **Errado:** Cada equipe criar seu próprio botão, menu e espaçamento.
- **Fonte:** `4.md` — Regra 3 ("Internal Consistency").

## CON-04 — Consistência visual sem apagar distinção
- **Regra:** Trate símbolos, ícones, imagens e cores de forma consistente, mas mantenha ícones de funções diferentes claramente distinguíveis em tamanhos pequenos.
- **Quando usar:** Ao definir iconografia, imagens de produto, bordas, pesos e cores.
- **Quando não usar:** Não aplique uniformidade cega que impeça diferenciar rapidamente os itens.
- **Certo:** Imagens de produto com mesma cor/espessura de borda e ícones de busca/salvamento bem distintos.
- **Errado:** Ícones de apps irmãos com formas e cores tão parecidas que ficam difíceis de diferenciar em telas pequenas.
- **Fonte:** `4.md` — Regra 4 ("Visual").

## CON-05 — Repita layout previsível de páginas, formulários e botões
- **Regra:** Decida onde ficam títulos, navegação, campos, obrigatórios e ações primária/secundária e repita essa posição em todas as páginas e etapas.
- **Quando usar:** Sites com vários tipos de página, formulários longos e assistentes em etapas.
- **Quando não usar:** Não force exatamente o mesmo layout em páginas de propósitos distintos — reutilize apenas os elementos comuns.
- **Certo:** Em todo o fluxo, ação principal à direita e "Cancelar"/"Concluir depois" à esquerda; campos obrigatórios marcados sempre igual.
- **Errado:** "Finish Later" mudar da direita para a esquerda entre etapas do check-in.
- **Fonte:** `4.md` — Regra 5 ("Page and Button Layout").

## CON-06 — Mantenha consistência com revisões contínuas
- **Regra:** Garanta consistência com revisões de design regulares e auditorias periódicas que sinalizem desvios e priorizem os piores ofensores.
- **Quando usar:** Continuamente, em equipes com ou sem padrão oficial.
- **Quando não usar:** Uma auditoria anual não substitui revisões regulares durante o desenho; correções menores podem aguardar reformulação.
- **Certo:** Revisões periódicas apontando desvios mais auditoria anual para reduzir dívida de UX.
- **Errado:** Publicar um guia de estilo e presumir que todos o seguirão sem revisão.
- **Fonte:** `4.md` — Regra 8 ("Fighting for Consistency").

## CON-07 — Potencialize componentes padrão sem adicionar elementos novos
- **Regra:** Dê personalidade reestilizando elementos já existentes: ícones no lugar de marcadores, aspas maiores e coloridas, links tratados e checkboxes/radios na cor da marca.
- **Quando usar:** Quando a interface está correta mas sem graça, com listas, citações, links e formulários existentes.
- **Quando não usar:** Os ícones devem fazer sentido para o conteúdo (ex.: cadeado para lista de segurança).
- **Certo:** Lista de segurança com ícone de cadeado; checkbox selecionado na cor da marca.
- **Errado:** Manter controles nativos crus quando se busca um visual polido.
- **Fonte:** `08-finishing-touches.md` — Regra 1 ("Supercharge the defaults", pp. 220–222).

## CON-08 — Quebre convenção ou formato tradicional só com justificativa clara
- **Regra:** Só quebre uma convenção ou formato tradicional de componente (dropdown com seções/colunas, tabela com colunas agrupadas, radios como cards) quando o padrão limitar a tarefa e o ganho superar o custo cognitivo.
- **Quando usar:** Quando a convenção não serve mais ao público ou quando a liberdade melhora claramente hierarquia/utilidade.
- **Quando não usar:** Não quebre padrões apenas para "ser diferente"; na maioria dos casos, consistência vence.
- **Certo:** Radios importantes como cards selecionáveis; reavaliar ícone obsoleto quando houver evidência de baixa compreensão.
- **Errado:** Trocar interação consagrada por algo novo sem ganho de tarefa.
- **Fonte:** `4.md` — Regra 9 ("Is Breaking a Convention Worthwhile?"); `08-finishing-touches.md` — Regra 6 ("Think outside the box", pp. 242–246).
