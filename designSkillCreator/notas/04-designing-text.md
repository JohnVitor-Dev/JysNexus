# Notas — 04-designing-text.md

> Fonte: refactoring-ui-md/capitulos/04-designing-text.md

## Regras

### Regra 1 — Use um conjunto limitado de tamanhos de fonte
- **Regra:** Defina uma escala tipográfica enxuta e escolha os tamanhos à mão, em vez de improvisar um valor diferente para cada texto.
- **Quando usar:** Em qualquer interface; escala manual é mais prática que escala modular matemática em UI.
- **Quando não usar:** Em conteúdo longo (artigos), onde uma escala modular por proporção pode funcionar bem.
- **Exemplo certo:** Escala fixa de poucos passos (ex.: 12, 14, 16, 18, 24, 30, 36) reutilizada em toda a UI.
- **Exemplo errado:** Usar 13, 14, 15, 16, 17, 18, 19, 20px conforme a tela pede, cada um em um lugar.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 102–105, "Establish a type scale" / "Hand-crafted scales".

### Regra 2 — Não defina a escala em `em`
- **Regra:** Use `px` ou `rem` para os tamanhos de fonte; `em` aninhado gera tamanhos calculados fora da escala.
- **Quando usar:** Sempre ao montar a escala tipográfica.
- **Quando não usar:** Exceção: largura de parágrafo em `em` é recomendada para controle de linha (ver Regra 5).
- **Exemplo certo:** Tamanhos em `px`/`rem` (16px, 20px, 24px).
- **Exemplo errado:** Pai com `1.25em` (20px) e filho com `.875em`, resultando em 17,5px (fora da escala).
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 106–107, "Avoid em units".

### Regra 3 — Escolha fontes com critério
- **Regra:** Para UI prefira sans-serif neutra; descarte fontes com menos de cinco pesos, priorize legibilidade e popularidade e observe boas referências.
- **Quando usar:** Ao escolher a família tipográfica do produto.
- **Quando não usar:** Fontes decorativas/condensadas com x-height baixo não servem para texto principal de UI.
- **Exemplo certo:** System font stack (`-apple-system, Segoe UI, Roboto, ...`) ou fonte popular com 10+ estilos.
- **Exemplo errado:** Fonte condensada de x-height curto usada no corpo da interface; fonte com apenas 2 pesos.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 108–112, "Use good fonts".

### Regra 4 — Limite a largura da linha
- **Regra:** Mantenha parágrafos entre 45 e 75 caracteres por linha (cerca de 20–35em), mesmo quando a área de conteúdo é mais larga.
- **Quando usar:** Em todo texto corrido; se houver imagens/componentes largos, restrinja só a largura dos parágrafos.
- **Quando não usar:** Passar de 75 caracteres é arriscado; evite salvo casos pontuais.
- **Exemplo certo:** Coluna de texto com `max-width: 65ch` (ou 20–35em) dentro de uma área maior.
- **Exemplo errado:** Parágrafo esticado por toda a largura do layout, com linhas de 120 caracteres.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 114–116, "Keep your line length in check".

### Regra 5 — Alinhe tamanhos mistos pela linha de base
- **Regra:** Quando tamanhos de fonte diferentes dividem a mesma linha, alinhe-os pela baseline, não pelo centro vertical.
- **Quando usar:** Título grande com ações pequenas na mesma linha, cabeçalhos de cards, barras de navegação.
- **Quando não usar:** Não há bom uso para centralizar verticalmente textos de tamanhos diferentes na mesma linha.
- **Exemplo certo:** Título grande à esquerda e link pequeno à direita com baselines alinhadas.
- **Exemplo errado:** Centralizar verticalmente título e ações, deixando as baselines desencontradas.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 118–120, "Baseline, not center".

### Regra 6 — Entrelinha proporcional à largura e ao tamanho
- **Regra:** Aumente a entrelinha com o comprimento da linha e diminua conforme o tamanho da fonte (inversamente proporcional).
- **Quando usar:** Sempre que o texto quebrar em linhas; linhas estreitas aceitam ~1.5, linhas largas podem exigir ~2.
- **Quando não usar:** Não aplique o mesmo line-height a tudo; títulos grandes podem usar 1, enquanto texto pequeno precisa de folga extra.
- **Exemplo certo:** Parágrafo largo com line-height 1.8–2; headline com line-height 1.
- **Exemplo errado:** Texto pequeno e largo com line-height fixo de 1.5 em toda a interface.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 122–125, "Line-height is proportional".

### Regra 7 — Nem todo link precisa de cor de destaque
- **Regra:** Reserve o tratamento chamativo de link (cor forte) para links dentro de parágrafo; em interfaces cheias de links, enfatize de forma sutil ou só no hover.
- **Quando usar:** Listas, menus, tabelas e navegação onde quase tudo é clicável.
- **Quando não usar:** Em texto corrido, o link isolado precisa se destacar e parecer clicável.
- **Exemplo certo:** Link em lista com peso maior/cor mais escura; links auxiliares só ganham sublinhado/cor no hover.
- **Exemplo errado:** Todos os links da página em roxo vibrante e sublinhados, competindo com ações principais.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 126–127, "Not every link needs a color".

### Regra 8 — Alinhe pensando na leitura
- **Regra:** Alinhe o texto à esquerda na direção do idioma; centralize só blocos curtos, alinhe números à direita em tabelas e ative hifenização em texto justificado.
- **Quando usar:** Esquerda para textos com mais de 2–3 linhas; direita para colunas numéricas; justificado apenas em visual editorial/impresso, com hifenização.
- **Quando não usar:** Não centralize texto longo; não justifique sem hifenização; não alinhe números à esquerda quando precisa compará-los.
- **Exemplo certo:** Parágrafo esquerda; headlines curtos centralizados; valores monetários à direita com decimais alinhados; justificado com `hyphens: auto`.
- **Exemplo errado:** Bloco de 6 linhas centralizado; tabela de números à esquerda; justificado sem hifenização gerando buracos entre palavras.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 128–131, "Align with readability in mind".

### Regra 9 — Ajuste letter-spacing só com propósito
- **Regra:** Confie no espaçamento original da fonte e altere letter-spacing apenas para apertar títulos de famílias largas ou abrir texto em caixa alta.
- **Quando usar:** Títulos com família de espaçamento largo (reduzir) e labels em ALL CAPS (aumentar para melhorar leitura).
- **Quando não usar:** Não tente o inverso — fonte de título usada em corpo pequeno com espaçamento ampliado não funciona; não mexa no corpo normal.
- **Exemplo certo:** Headline de fonte larga com `letter-spacing` negativo leve; rótulo em maiúsculas com `letter-spacing` positivo.
- **Exemplo errado:** Texto corrido com letter-spacing apertado; fonte display condensada usada em texto pequeno.
- **Fonte:** refactoring-ui-md/capitulos/04-designing-text.md, p. 132–134, "Use letter-spacing effectively".
