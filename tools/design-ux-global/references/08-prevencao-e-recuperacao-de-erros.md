# Prevenção e Recuperação de Erros

Regras consolidadas sobre prevenção de erros (slips vs mistakes, restrições, sugestões, defaults, formatação flexível) e diagnóstico/recuperação (visibilidade, comunicação, eficiência e falha total).

- **Fontes:** `5.md`, `9.md`, `4.md` (R6), `ten-usability-heuristics.md` (H5, H9)

## Prevenção de Erros

### ERR-P01 — Projete para prevenir erros e diferencie lapsos de compreensão
- **Regra:** Assuma o erro como falha do design e diagnostique separadamente lapsos inconscientes (slips) de erros de modelo mental (mistakes) para escolher a prevenção adequada.
- **Quando usar:** Ao analisar erros recorrentes ou projetar qualquer fluxo de entrada.
- **Quando não usar:** Não remova mensagens de erro; não aplique máscara rígida quando o problema real é o usuário não entender o conceito do campo.
- **Certo:** Trocar entrada de data propensa a erro por seletor; explicar conceito quando há mistake.
- **Errado:** Dizer "você digitou errado, tenha cuidado" sem melhorar o campo.
- **Fonte:** `5.md` — Regras 1 e 2; `ten-usability-heuristics.md` — H5.

### ERR-P02 — Use restrições úteis e confirmação seletiva
- **Regra:** Quando há regras objetivas, restrinja opções inválidas na origem; para ações de alto custo ou irreversíveis, confirme antes de executar.
- **Quando usar:** Datas de ida e volta, faixas numéricas e ações destrutivas ou de alto custo.
- **Quando não usar:** Não restrinja opções legítimas sem regra clara; não peça confirmação para tudo (causa fadiga).
- **Certo:** Impedir selecionar data de volta anterior à ida; confirmar exclusão irreversível.
- **Errado:** Permitir qualquer data e só rejeitar após envio do formulário.
- **Fonte:** `5.md` — Regra 3 ("Include Helpful Constraints"); `ten-usability-heuristics.md` — H5.

### ERR-P03 — Ofereça sugestões contextuais e bons padrões (defaults)
- **Regra:** Reduza digitação e memória oferecendo sugestões clicáveis durante a digitação e defaults sensatos/comuns ajustáveis pelo usuário.
- **Quando usar:** Buscas, seleções em catálogos grandes, datas, horários e opções repetitivas.
- **Quando não usar:** Em entradas livres/criativas sem catálogo ou quando um default pode induzir escolha errada sem perceber.
- **Certo:** Busca com sugestões clicáveis; lembretes com "Amanhã", "Próxima semana", "Em uma hora".
- **Errado:** Busca sem sugestões levando a "nenhum resultado" por erro de digitação.
- **Fonte:** `5.md` — Regras 4 e 5 ("Offer Suggestions" / "Choose Good Defaults").

### ERR-P04 — Aceite e formate entradas de forma flexível (padrões do setor)
- **Regra:** Para dados com formato conhecido (telefones, datas, documentos), use controles consagrados, aceite formatos naturais e formate/normalize automaticamente.
- **Quando usar:** Telefones, números longos, documentos e datas em todas as ocorrências do produto.
- **Quando não usar:** Quando o formato exato é parte do valor (ex.: senhas ou códigos sensíveis) ou em texto livre.
- **Certo:** Campo de telefone que insere parênteses/hífens e ignora símbolos extras; seletor de calendário para datas.
- **Errado:** Rejeitar "(777) 555-1212" exigindo "7775551212"; data em texto livre sem formato indicado.
- **Fonte:** `5.md` — Regra 6 ("Use Forgiving Formatting"); `4.md` — Regra 6 ("User-Entered Data").

### ERR-P05 — Reduza carga mental em tarefas familiares
- **Regra:** Forneça pistas visuais e precisão suficiente para poupar memória de trabalho, pois lapsos acontecem mais em tarefas automáticas executadas até por especialistas.
- **Quando usar:** Fluxos repetitivos e de alta familiaridade.
- **Quando não usar:** Não presuma que "experientes lembram" nem negligencie usuários novos.
- **Certo:** Destacar visualmente qual campo está sendo editado em seletor de datas.
- **Errado:** Omitir pistas visuais confiando na memória do usuário.
- **Fonte:** `5.md` — Regra 7 ("General Guidelines for Preventing Slips").

## Diagnóstico e Recuperação de Erros

### ERR-R01 — Exiba o erro perto da origem com indicadores redundantes
- **Regra:** Posicione a mensagem junto ao campo/ação que falhou e combine múltiplos indicadores (texto, ícone, contraste, borda), nunca apenas cor.
- **Quando usar:** Em erros de formulário ou componente específico; falhas globais sem origem pontual usam banner/aviso de página.
- **Quando não usar:** Nunca sinalize erro apenas com cor ou animação isolada.
- **Certo:** Campo com borda vermelha, ícone de alerta e texto explicativo logo abaixo.
- **Errado:** Apenas borda vermelha sem texto, ou erro de campo exibido só em banner no topo.
- **Fonte:** `9.md` — Regras 1 e 2 ("Visibility Guidelines"); `ten-usability-heuristics.md` — H9.

### ERR-R02 — Ajuste formato pelo impacto e não exiba erro prematuramente
- **Regra:** Use avisos leves (sem vermelho/modal) para impactos baixos e modais só para erros severos; não acuse erro antes de o usuário tentar completar a ação.
- **Quando usar:** Diferenciar "bom saber" de bloqueios; mostrar requisitos em tempo real só em campos propensos a erro (ex.: senha) sem bloquear.
- **Quando não usar:** Não dispare "campo obrigatório" ao sair de campo vazio durante exploração; não use modal bloqueante para atraso leve.
- **Certo:** Atraso de entrega em aviso neutro; falha de pagamento em modal; requisitos de senha visíveis enquanto digita.
- **Errado:** Erro de e-mail obrigatório ao sair do campo vazio; modal vermelho bloqueante para aviso informativo.
- **Fonte:** `9.md` — Regras 3 e 4 ("Visibility Guidelines").

### ERR-R03 — Use linguagem humana, precisa, construtiva e sem culpar o usuário
- **Regra:** Escreva erros sem códigos técnicos ou jargão, descrevendo exatamente o problema, oferecendo próximo passo concreto e mantendo tom neutro/positivo (sem "inválido", "ilegal" ou humor).
- **Quando usar:** Em toda mensagem voltada ao usuário final; códigos técnicos ficam apenas para diagnóstico.
- **Quando não usar:** Não use "Ocorreu um erro" genérico nem piadas (humor cansa em erros frequentes).
- **Certo:** "Nenhum restaurante corresponde aos filtros escolhidos. Remova um filtro para ver opções." / "Faltam R$ 20 para frete no mesmo dia."
- **Errado:** "Erro 404" / "Valor inválido. Você não comprou o suficiente."
- **Fonte:** `9.md` — Regras 5, 6, 7 e 8 ("Communication Guidelines"); `ten-usability-heuristics.md` — H9.

### ERR-R04 — Previna esquecimentos previsíveis e preserve o que foi preenchido
- **Regra:** Alerte sobre erros comuns antes de concluir a ação e mantenha todos os dados digitados para correção sem obrigar recomeçar.
- **Quando usar:** Formulários, uploads, envios (ex.: citou anexo mas não anexou).
- **Quando não usar:** Não bloqueie fluxo com alertas para erros improváveis ou já visíveis; nunca limpe campos ao validar.
- **Certo:** Avisar "você mencionou anexo, mas não anexou arquivo"; manter e-mail digitado para edição.
- **Errado:** Recarregar o formulário vazio após erro de validação.
- **Fonte:** `9.md` — Regras 9 e 10 ("Efficiency Guidelines").

### ERR-R05 — Reduza esforço de correção e eduque concisamente sobre o sistema
- **Regra:** Quando houver correção provável, ofereça seleção em poucos cliques; explique brevemente a regra do sistema causadora do erro com link opcional para detalhes.
- **Quando usar:** Incompatibilidades previsíveis (ex.: cidade × CEP) e regras desconhecidas pelo usuário (ex.: área imprimível).
- **Quando não usar:** Não sugira correção única quando há muitas causas ambíguas; não sobrecarregue a mensagem com texto longo.
- **Certo:** "Cidade e CEP não conferem" com botão para escolher a cidade sugerida; "Texto fora da área imprimível será cortado" + link "Saiba mais".
- **Errado:** Apenas dizer que há erro e exigir pesquisa externa; omitir regra do sistema até após o corte.
- **Fonte:** `9.md` — Regras 11 e 12 ("Efficiency Guidelines").

### ERR-R06 — Novidade/leveza apenas em falha total e rara
- **Regra:** Combine desculpa sincera com toque inesperado apenas em indisponibilidade catastrófica e rara, quando não há ação corretiva nem dados em risco.
- **Quando usar:** Servidores totalmente fora do ar onde o usuário só pode aguardar ou tentar mais tarde.
- **Quando não usar:** Nunca em erros comuns, frequentes, de pagamento ou com dados do usuário em risco.
- **Certo:** Tela de manutenção com mensagem leve e informativa.
- **Errado:** Piada em erro de pagamento que pode ter perdido o pedido.
- **Fonte:** `9.md` — Regra 13 ("Mitigate Failure with Novelty in Dire Situations").
