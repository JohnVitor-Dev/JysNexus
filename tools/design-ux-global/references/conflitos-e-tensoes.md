# Conflitos e Tensões Entre as Notas

Registro explícito das tensões encontradas entre regras de Refactoring UI e heurísticas de usabilidade. O objetivo **não** é criar uma regra nova, mas orientar a decisão conforme o contexto descrito nas próprias fontes.

## TEN-01 — Minimalismo / Menos ruído × Necessidade de informação / Densidade
- **Lado A:** Reduzir ruído, remover elementos irrelevantes e começar com espaço de sobra (`8.md` R2/R5; `ten-usability-heuristics.md` H8; `03-layout-and-spacing.md` R1/R3; `08-finishing-touches.md` R4 ocultar abas/filtros sem função em estado vazio).
- **Lado B:** Não omitir informação necessária à tarefa; visual "clean" ou flat não garante o heurístico; interfaces densas podem ser adequadas quando entregam apenas o necessário (`8.md` R2/R3 — caso 16Personalities vs. HelloBar; `03-layout-and-spacing.md` R1/R3 — dashboards e tabelas largas).
- **Como decidir pelo contexto das notas:** Pergunte se o elemento apoia a tarefa atual do usuário. Se não apoia, remova ou revele progressivamente (`8.md` R5). Se é necessário para agir ou entender o serviço (como explicar o produto na home), mantenha mesmo que aumente a densidade visual. Em dashboards/tabelas, compacte de forma deliberada, não por padrão.

## TEN-02 — Consistência e convenções × Quebra de convenção / "Pensar fora da caixa"
- **Lado A:** Seguir padrões internos e convenções externas reduz carga cognitiva e atende expectativas (`4.md` R1/R2/R5/R9; `ten-usability-heuristics.md` H4; `01-starting-from-scratch.md` R6).
- **Lado B:** Formatos tradicionais não são obrigatórios — dropdowns com colunas/ícones, tabelas agrupadas e radios como cards podem melhorar hierarquia e utilidade (`08-finishing-touches.md` R6; `09-leveling-up.md` R1). Além disso, consistência visual excessiva pode apagar distinção entre ícones (`4.md` R4).
- **Como decidir pelo contexto das notas:** Mantenha a convenção na maioria dos casos (`4.md` R9). Só quebre quando houver evidência de que o padrão limita a tarefa ou não faz mais sentido para o público e o ganho de eficiência/hierarquia superar o custo cognitivo. Em iconografia, preserve distinção em tamanhos pequenos (`4.md` R4).

## TEN-03 — Feedback / Confirmação / Ajuda proativa × Não interromper fluxo e evitar fadiga
- **Lado A:** Informar toda ação com consequência, comunicar mudanças externas antes que ocorram, confirmar ações de alto custo e oferecer ajuda quando necessário (`1.md` R1/R6/R7; `ten-usability-heuristics.md` H1/H5; `3.md` R6).
- **Lado B:** Não usar spinner em ações instantâneas (`1.md` R2), não usar modal para mudanças triviais ou avisos leves (`1.md` R6; `9.md` R3), não confirmar tudo para evitar fadiga (`ten-usability-heuristics.md` H5), não forçar assistentes em ações repetidas (`7.md` R2), não exibir erro prematuro no blur (`9.md` R4) e preferir ajuda contextual/pull com opção de pular (`10.md` R1/R3).
- **Como decidir pelo contexto das notas:** Calibre o canal pela gravidade e frequência. Alto impacto, irreversível ou silencioso com consequência → aviso/confirmação explícita ou modal. Rotineiro, leve, instantâneo ou repetitivo → indicador discreto, feedback inline ou ajuda pull dispensável.

## TEN-04 — Rótulos como último recurso × Clareza, acessibilidade e reconhecimento
- **Lado A:** Em cards e listas, evitar "rótulo: valor" e deixar o formato do dado falar por si (`02-hierarchy-is-everything.md` R6).
- **Lado B:** Formulários exigem rótulo para acessibilidade (`02-hierarchy-is-everything.md` R6), ícones não universais precisam de texto ao menos no início (`6.md` R3), e botões de saída/cancelamento devem usar rótulo textual para evitar ambiguidade (`3.md` R5/R6).
- **Como decidir pelo contexto das notas:** Em exibição de dados autoexplicativos (e-mail, preço, "12 em estoque"), dispense ou suavize o rótulo. Em formulários, especificações técnicas, ícones abstratos e ações de saída/cancelamento que descartam trabalho, mantenha rótulo explícito.

## TEN-05 — Múltiplos métodos e caminhos rápidos × Não duplicar funções
- **Lado A:** Permitir vários métodos para a mesma tarefa e oferecer caminho guiado + atalho rápido para públicos distintos (`7.md` R1/R3; `ten-usability-heuristics.md` H7).
- **Lado B:** Flexibilidade não é duplicar funcionalidade nem espalhar o mesmo comando em vários lugares com nomes diferentes, pois isso aumenta o esforço de aprendizagem (`7.md` R4).
- **Como decidir pelo contexto das notas:** Ofereça alternativa quando ela atender níveis de experiência ou esforços distintos (ex.: menu visível + atalho exibido no próprio item; colar lista vs mala direta). Evite repetir o mesmo botão/ação em vários locais competindo entre si.

## TEN-06 — Personalidade, estética e leveza × Neutralidade, legibilidade e tom sem humor
- **Lado A:** Escolher personalidade explícita, potencializar controles padrão, usar conotações positivas/estética e considerar novidade em falha total (`01-starting-from-scratch.md` R5; `08-finishing-touches.md` R1–R3; `8.md` R1/R7; `9.md` R13).
- **Lado B:** Priorizar legibilidade (sans-serif neutra, contraste ≥ 4,5:1 / 3:1), evitar cores festivas em contextos críticos/sensíveis e não usar humor em erros comuns ou com dados em risco (`04-designing-text.md` R3; `05-working-with-color.md` R7; `8.md` R7/R8; `9.md` R8/R13).
- **Como decidir pelo contexto das notas:** Subordine estética à clareza, ao contraste e à adequação à persona/cultura (`8.md` R1/R8). Reserve novidade/leveza em erro exclusivamente para indisponibilidade total e rara sem perda de dados (`9.md` R13).

## TEN-07 — Links em cor de destaque × Ênfase discreta
- **Lado A:** Em texto corrido, links precisam se destacar para parecerem clicáveis (`04-designing-text.md` R7); o acabamento também cita links com cor/peso/underline (`08-finishing-touches.md` R1) e signifiers para não confundir link com texto estático (`8.md` R5).
- **Lado B:** Em interfaces cheias de links (menus, listas, tabelas), colorir e sublinhar todos os links cria competição visual com as ações principais (`04-designing-text.md` R7).
- **Como decidir pelo contexto das notas:** Reserve cor forte para links isolados dentro de parágrafos. Em listas, menus e tabelas, use peso/tom sutil e destaque completo no hover — mantendo sempre distinção clara em relação ao texto não clicável.

## TEN-08 — Design flat (sem sombras) × Profundidade por sombra e luz
- **Lado A:** Emular fonte de luz superior e usar escala de sombras (inclusive em duas camadas) para expressar eixo Z e interação (`06-creating-depth.md` R1/R4/R5/R7/R8).
- **Lado B:** Interfaces flat também comunicam profundidade sem sombras difusas, usando variação de luminosidade em relação ao fundo ou sombras sólidas sem blur (`06-creating-depth.md` R9).
- **Como decidir pelo contexto das notas:** Se o sistema usa estética flat, prefira contraste de cor ou sombra sólida curta sem blur. Se o sistema usa elevação realista, aplique luz superior + escala fixa de sombras suaves e atenue a sombra de contato nas alturas maiores. Não misture as duas linguagens sem propósito.

## TEN-09 — Formatação flexível × Restrições úteis
- **Lado A:** Restringir a entrada para tornar escolhas inválidas impossíveis quando há regras objetivas (`5.md` R3).
- **Lado B:** Aceitar formatos naturais de digitação e normalizar/formatar automaticamente sem rejeitar símbolos comuns (`5.md` R6; `4.md` R6).
- **Como decidir pelo contexto das notas:** Restrinja quando o domínio define um conjunto fechado ou lógico (ex.: volta não pode ser antes da ida). Aceite e formate com tolerância quando o usuário digita dados livres com convenções variadas (ex.: telefone com ou sem parênteses/hífen). Não reformate quando o formato exato faz parte do significado (ex.: senhas).

## TEN-10 — Bordas de acento e destaque × Usar menos bordas
- **Lado A:** Bordas/faixas de acento adicionam cor e destaque em cards, alertas e itens ativos (`08-finishing-touches.md` R2).
- **Lado B:** Bordas em excesso poluem o layout; antes de usar borda para separar, teste sombra sutil, diferença de fundo ou mais espaço (`08-finishing-touches.md` R5).
- **Como decidir pelo contexto das notas:** Use bordas de acento de forma pontual para comunicar destaque/estado (não como separador genérico). Para separar grupos ou contêineres, prefira espaço, mudança de fundo ou sombra antes de adicionar bordas.

## TEN-11 — Não bloquear o Voltar do navegador × Formulários com estado
- **Lado A:** Nunca desabilitar o botão Voltar do navegador; Voltar deve recuar um passo real (`3.md` R1/R2).
- **Lado B:** Alguns formulários ou fluxos com estado podem quebrar ou perder preenchimento se o usuário voltar diretamente (`3.md` R2).
- **Como decidir pelo contexto das notas:** Preserve o preenchimento sempre que possível. Se o retorno realmente impedir manter o estado, não bloqueie silenciosamente — exiba aviso claro com opção de cancelar o retorno antes de descartar trabalho (`3.md` R2).
