# Feedback, Visibilidade de Status, Controle e Liberdade

Regras consolidadas sobre feedback imediato, progresso, transparência de estado, navegação de volta, saídas descobríveis, cancelamento e reversibilidade (Undo/Redo).

- **Fontes:** `1.md`, `3.md`, `ten-usability-heuristics.md` (H1, H3)

## Visibilidade de Status e Feedback

### FDB-01 — Dê feedback imediato a toda ação e mostre progresso em operações demoradas
- **Regra:** Toda interação deve gerar resposta perceptível imediata; processos não instantâneos devem exibir indicador de progresso.
- **Quando usar:** Cliques, seleções, envios, toques, carregamentos, esperas de rede e importações; feedback imediato também ajuda a localizar e corrigir erros.
- **Quando não usar:** Quando o próprio efeito visual já confirma a ação (manipulação direta) ou quando a resposta é instantânea (spinner só pisca e polui).
- **Certo:** Botão selecionado muda de cor e mostra check; barra ou spinner durante salvamento/carregamento.
- **Errado:** Botão clicado não reage enquanto carrega e o usuário clica várias vezes por insegurança.
- **Fonte:** `1.md` — Regras 1, 2 e 9 ("Appropriate Feedback"); `ten-usability-heuristics.md` — H1.

### FDB-02 — Dê feedback mínimo mesmo sem tela
- **Regra:** Fluxos ou dispositivos sem interface visual ainda devem sinalizar que ouviram ou aceitaram o comando.
- **Quando usar:** Assistentes de voz, dispositivos físicos e interações sem retorno visual direto.
- **Quando não usar:** Com tela disponível, prefira feedback mais informativo e contínuo.
- **Certo:** Anel de luz acende enquanto o dispositivo escuta e confirma recebimento.
- **Errado:** Comando de voz executado em silêncio.
- **Fonte:** `1.md` — Regra 3 ("Appropriate Feedback", linha 52).

### FDB-03 — Exiba o estado atual relevante para decisão e controle
- **Regra:** Mostre apenas informações de estado e bastidores que ajudem o usuário a avaliar a situação e decidir o próximo passo.
- **Quando usar:** Velocidade, saldo, andamento, estoque baixo, item esgotado, progresso para frete grátis ou falhas que impedem a ação.
- **Quando não usar:** Não exponha detalhes técnicos irrelevantes (ex.: arquivos JS baixando) nem números exatos sem impacto na decisão.
- **Certo:** Avisar "poucas unidades" ou "esgotado"; indicador "você está aqui".
- **Errado:** Exibir variáveis internas de funcionamento ou estoque exato irrelevante.
- **Fonte:** `1.md` — Regras 4 e 5 ("Knowledge Is Power" / "Compel Users to Action"); `ten-usability-heuristics.md` — H1.

### FDB-04 — Escolha o canal de comunicação proporcional à gravidade
- **Regra:** Comunique mudanças relevantes por indicador, notificação ou diálogo modal conforme o impacto para o usuário.
- **Quando usar:** Modal apenas para mudanças de alto impacto que exigem decisão consciente; indicadores/notificações para o restante.
- **Quando não usar:** Não use modal para microatualizações rotineiras ou triviais.
- **Certo:** Modal para alteração crítica que exige decisão; notificação discreta para atualização menor.
- **Errado:** Diálogo modal interrompendo o fluxo para cada mudança irrelevante.
- **Fonte:** `1.md` — Regra 6 ("Compel Users to Action", linha 69).

### FDB-05 — Nunca altere estado com consequência sem informar e preservar controle
- **Regra:** Comunique claramente antes de mudanças com consequência ou alterações externas/temporais, mantendo o contexto visível para o usuário decidir como prosseguir.
- **Quando usar:** Remoção de itens, expiração, indisponibilidade, erro parcial ou alterações automáticas.
- **Quando não usar:** Mesmo quando não houver alternativa de ação, explique o que ocorreu.
- **Certo:** Manter itens esgotados visíveis na lista com mensagem e opção de remover ou guardar.
- **Errado:** Itens indisponíveis simplesmente desaparecerem da lista sem explicação.
- **Fonte:** `1.md` — Regras 7 e 8 ("Communication Creates Trust", linhas 77–83).

## Controle e Liberdade

### CTL-01 — Voltar sempre recua um passo real (sem bloquear o navegador)
- **Regra:** O controle Voltar (da UI e do navegador) deve retornar ao ponto exato anterior; em overlays/lightboxes que parecem novas páginas, Voltar equivale a Fechar.
- **Quando usar:** Fluxos em etapas, listas com detalhes, modais/drawers/lightboxes e formulários longos.
- **Quando não usar:** "Voltar" nunca deve agir como "Cancelar" (se quiser sair do fluxo, use Cancelar separado); se voltar quebrar um formulário com estado, avise e permita cancelar o retorno em vez de bloquear.
- **Certo:** Voltar fecha o drawer de avaliações e volta à página do produto; formulário preserva dados ou exibe aviso antes de descartar.
- **Errado:** Voltar reiniciar a busca perdendo a lista; bloquear o botão Voltar do navegador.
- **Fonte:** `3.md` — Regras 1, 2 e 3.

### CTL-02 — Saídas visíveis, contrastantes e com rótulo claro
- **Regra:** Posicione Fechar, Sair e Cancelar onde o usuário espera (ex.: "X" no canto superior direito de lightbox), com alto contraste, acompanhados de texto quando houver risco de ambiguidade.
- **Quando usar:** Modais, popups, lightboxes e fluxos; permita cancelar uma tarefa em andamento a qualquer momento.
- **Quando não usar:** Só omita rótulo se o ícone for universal e o espaço impossibilitar texto; nunca use "X" ambíguo em fluxos que descartam trabalho sem rótulo "Cancelar" ou confirmação.
- **Certo:** Overlay com botão "Fechar" visível no canto superior direito; "Cancelar" que pergunta se quer salvar rascunho ou excluir.
- **Errado:** Link "Fechar" escondido fora do overlay com baixo contraste; "X" no topo que cancela transferência inteira sem esclarecer se salva dados.
- **Fonte:** `3.md` — Regras 4, 5 e 6; `ten-usability-heuristics.md` — H3.

### CTL-03 — Todo estado alterado deve ser reversível e com Undo descobrível
- **Regra:** Ofereça forma visível e acessível de desfazer alterações de estado (não apenas atalho oculto ou gesto obscuro), suportando múltiplos Undo/Redo em ações sequenciais.
- **Quando usar:** Exclusões, edições, adições ao carrinho e configurações; mantenha Undo no menu/barra ou em snackbar com tempo suficiente e sem confundir "Reset" com "Undo".
- **Quando não usar:** Em ações irreversíveis e raras (ex.: envio definitivo), use confirmação prévia em vez de undo.
- **Certo:** Link "Remover" desfaz adição ao carrinho; editor com Undo/Redo no menu exibindo atalhos.
- **Errado:** Apagar texto sem recuperação; Undo que só existe via shake-to-undo ou snackbar que some rápido demais.
- **Fonte:** `3.md` — Regras 7 e 8; `ten-usability-heuristics.md` — H3 ("User Control and Freedom").
