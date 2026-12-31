# Tipografia, Leitura e Linguagem Familiar

Regras consolidadas sobre escala tipográfica, escolha de fontes, comprimento de linha, alinhamento, entrelinha, links, espaçamento entre letras, linguagem do usuário, metáforas reais e ordem lógica.

- **Fontes:** `04-designing-text.md`, `2.md`, `4.md` (R7), `ten-usability-heuristics.md` (H2)

## TIP-01 — Use um conjunto limitado de tamanhos de fonte
- **Regra:** Defina uma escala tipográfica enxuta e escolha os tamanhos à mão, em vez de improvisar valores diferentes para cada texto.
- **Quando usar:** Em qualquer interface; escala manual é mais prática que escala modular matemática em UI.
- **Quando não usar:** Em conteúdo longo (artigos), uma escala modular por proporção pode funcionar bem.
- **Certo:** Escala fixa (ex.: 12, 14, 16, 18, 24, 30, 36px) reutilizada em toda a UI.
- **Errado:** Usar 13, 14, 15, 16, 17, 18, 19, 20px conforme a tela pede.
- **Fonte:** `04-designing-text.md` — Regra 1 ("Establish a type scale" / "Hand-crafted scales", pp. 102–105).

## TIP-02 — Não defina a escala tipográfica em `em`
- **Regra:** Use `px` ou `rem` para tamanhos de fonte; `em` aninhado gera tamanhos calculados fora da escala.
- **Quando usar:** Sempre ao montar a escala tipográfica.
- **Quando não usar:** Exceção: largura de parágrafo em `em` (20–35em) é recomendada para controle de linha (ver TIP-04).
- **Certo:** Tamanhos em `px`/`rem` (16px, 20px, 24px).
- **Errado:** Pai com `1.25em` (20px) e filho com `.875em`, resultando em 17,5px fora da escala.
- **Fonte:** `04-designing-text.md` — Regra 2 ("Avoid em units", pp. 106–107).

## TIP-03 — Escolha fontes com critério e repertório de pesos
- **Regra:** Para UI prefira sans-serif neutra; descarte fontes com menos de cinco pesos, priorize legibilidade e popularidade e observe boas referências.
- **Quando usar:** Ao escolher a família tipográfica do produto.
- **Quando não usar:** Fontes decorativas/condensadas com x-height baixo não servem para texto principal de UI.
- **Certo:** System font stack ou fonte popular com 10+ estilos.
- **Errado:** Fonte condensada de x-height curto no corpo da interface; fonte com apenas 2 pesos.
- **Fonte:** `04-designing-text.md` — Regra 3 ("Use good fonts", pp. 108–112).

## TIP-04 — Limite a largura da linha (45–75 caracteres)
- **Regra:** Mantenha parágrafos entre 45 e 75 caracteres por linha (cerca de 20–35em), mesmo quando a área de conteúdo é mais larga.
- **Quando usar:** Em todo texto corrido; se houver imagens/componentes largos, restrinja só a largura dos parágrafos.
- **Quando não usar:** Passar de 75 caracteres é arriscado; evite salvo casos pontuais.
- **Certo:** Coluna de texto com `max-width: 65ch` (ou 20–35em) dentro de uma área maior.
- **Errado:** Parágrafo esticado por todo o layout com linhas de 120 caracteres.
- **Fonte:** `04-designing-text.md` — Regra 4 ("Keep your line length in check", pp. 114–116).

## TIP-05 — Alinhe tamanhos mistos pela linha de base
- **Regra:** Quando tamanhos de fonte diferentes dividem a mesma linha, alinhe-os pela baseline, não pelo centro vertical.
- **Quando usar:** Título grande com ações pequenas na mesma linha, cabeçalhos de cards, barras de navegação.
- **Quando não usar:** Não há bom uso para centralizar verticalmente textos de tamanhos diferentes na mesma linha.
- **Certo:** Título grande à esquerda e link pequeno à direita com baselines alinhadas.
- **Errado:** Centralizar verticalmente título e ações deixando baselines desencontradas.
- **Fonte:** `04-designing-text.md` — Regra 5 ("Baseline, not center", pp. 118–120).

## TIP-06 — Entrelinha proporcional à largura e inversa ao tamanho
- **Regra:** Aumente a entrelinha com o comprimento da linha e diminua conforme o tamanho da fonte.
- **Quando usar:** Sempre que o texto quebrar em linhas; linhas estreitas aceitam ~1.5, linhas largas podem exigir ~2.
- **Quando não usar:** Não aplique o mesmo `line-height` a tudo; títulos grandes podem usar 1, enquanto texto pequeno precisa de folga extra.
- **Certo:** Parágrafo largo com `line-height` 1.8–2; headline com `line-height` 1.
- **Errado:** Texto pequeno e largo com `line-height` fixo de 1.5 em toda a interface.
- **Fonte:** `04-designing-text.md` — Regra 6 ("Line-height is proportional", pp. 122–125).

## TIP-07 — Nem todo link precisa de cor de destaque
- **Regra:** Reserve cor forte para links dentro de parágrafo; em interfaces cheias de links, enfatize de forma sutil ou apenas no hover.
- **Quando usar:** Listas, menus, tabelas e navegação onde quase tudo é clicável.
- **Quando não usar:** Em texto corrido, o link isolado precisa se destacar e parecer clicável.
- **Certo:** Link em lista com peso maior/cor mais escura; links auxiliares com sublinhado/cor no hover.
- **Errado:** Todos os links da página em cor vibrante e sublinhados competindo com ações principais.
- **Fonte:** `04-designing-text.md` — Regra 7 ("Not every link needs a color", pp. 126–127).

## TIP-08 — Alinhe pensando na leitura
- **Regra:** Alinhe texto corrido à esquerda na direção do idioma; centralize só blocos curtos, alinhe números à direita em tabelas e ative hifenização se justificar.
- **Quando usar:** Esquerda para textos com mais de 2–3 linhas; direita para colunas numéricas; justificado apenas em visual editorial/impresso com hifenização.
- **Quando não usar:** Não centralize texto longo; não justifique sem hifenização; não alinhe números à esquerda quando é preciso compará-los.
- **Certo:** Parágrafo à esquerda; headlines curtos centralizados; valores monetários à direita; justificado com `hyphens: auto`.
- **Errado:** Bloco de 6 linhas centralizado; tabela de números à esquerda; justificado sem hifenização gerando buracos.
- **Fonte:** `04-designing-text.md` — Regra 8 ("Align with readability in mind", pp. 128–131).

## TIP-09 — Ajuste `letter-spacing` só com propósito
- **Regra:** Confie no espaçamento original da fonte e altere `letter-spacing` apenas para apertar títulos de famílias largas ou abrir texto em caixa alta.
- **Quando usar:** Títulos com família de espaçamento largo (reduzir) e labels em ALL CAPS (aumentar).
- **Quando não usar:** Não use fonte de título em corpo pequeno com espaçamento ampliado; não mexa no corpo normal.
- **Certo:** Headline de fonte larga com `letter-spacing` negativo leve; rótulo em maiúsculas com `letter-spacing` positivo.
- **Errado:** Texto corrido com `letter-spacing` apertado; fonte display condensada em texto pequeno.
- **Fonte:** `04-designing-text.md` — Regra 9 ("Use letter-spacing effectively", pp. 132–134).

## TIP-10 — Fale a língua do usuário e explique siglas antes de abreviar
- **Regra:** Use palavras e conceitos familiares ao usuário (você ≠ usuário), evitando jargão interno, e apresente o significado completo de qualquer sigla antes de abreviá-la.
- **Quando usar:** Em todo texto de UI, rótulos, títulos, mensagens e explicações.
- **Quando não usar:** Para público expert que domina e espera o jargão técnico — mas ainda assim não presuma que seu vocabulário é idêntico ao dele.
- **Certo:** Definir um termo do domínio com exemplo e nome completo antes da sigla.
- **Errado:** Página "About" cheia de jargão de TI e acrônimos sem definição prévia.
- **Fonte:** `2.md` — Regras 1, 2 e 3 ("Using Specific and Familiar Language for Users"); `ten-usability-heuristics.md` — H2.

## TIP-11 — Use metáforas reais, mapeamento natural e ordem lógica
- **Regra:** Faça controles e fluxos evocarem objetos, atividades e mapeamentos espaciais conhecidos (ex.: mais = cima, menos = baixo) e apresente informações e avisos na ordem natural do processo.
- **Quando usar:** Ao modelar controles, direções, etapas sequenciais e notificações contextuais; combine linguagem, metáfora e ordem em conjunto.
- **Quando não usar:** Não copie skeuomorfismo visual ultrapassado nem force analogias artificiais; cuidado com diferenças culturais em metáforas espaciais.
- **Certo:** Controles de fogão alinhados às bocas; volume mais acima de menos; aviso de conta existente dentro do passo relevante.
- **Errado:** Controles sem paralelo real; inundar a tela inicial com avisos de etapas futuras fora de ordem.
- **Fonte:** `2.md` — Regras 4, 5, 6, 7 e 8; `ten-usability-heuristics.md` — H2 ("Match Between the System and the Real World").

## TIP-12 — Mantenha tom de voz consistente em todos os canais
- **Regra:** Alinhe o tom de voz do produto, das mensagens de erro e do marketing para uma experiência coerente.
- **Quando usar:** Ao redigir textos de interface, erros, comunicações e divulgação de um mesmo produto.
- **Quando não usar:** O tom pode se adaptar ao contexto (um erro pede clareza e ação), sem contradizer a personalidade geral.
- **Certo:** Site e mensagens de erro com o mesmo tom acolhedor e útil.
- **Errado:** Home convidativa convivendo com erro robótico e pouco útil.
- **Fonte:** `4.md` — Regra 7 ("Content").
