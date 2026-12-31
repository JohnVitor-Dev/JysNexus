---
name: design-ux-global
description: Revisa, audita ou orienta o projeto de interfaces (telas, fluxos, formulários, componentes, wireframes, screenshots, código de UI ou especificações) com foco em design visual e usabilidade. Use quando o usuário pedir avaliação de UX/UI, auditoria heurística, análise de hierarquia, espaçamento, tipografia, cor/contraste, profundidade, imagens, consistência, feedback, controle, prevenção/recuperação de erros ou ajuda. Não use para decisões de backend, infraestrutura, arquitetura de código sem impacto visual/interativo ou tarefas fora de design e UX.
---

# design-ux-global

Skill de escopo fechado para **auditar, revisar ou projetar interfaces** combinando as regras de *Refactoring UI* e as *10 Heurísticas de Usabilidade* consolidadas em [`references/`](references/).

## Escopo

- **Faz:** avalia e orienta hierarquia visual, minimalismo útil, layout/espaçamento, tipografia, linguagem do usuário, cor/contraste, profundidade, imagens, consistência, feedback/status, controle/liberdade, prevenção/recuperação de erros, reconhecimento, eficiência, ajuda e estados vazios.
- **Não faz:** não inventa requisitos de produto, personas ou telas ausentes; não decide regras de negócio, banco de dados, APIs ou arquitetura interna; não aplica regras fora do conjunto consolidado em `references/`.

## Critérios de entrada

Antes de executar, precisa existir pelo menos **um** artefato concreto da interface:
- descrição textual da tela ou fluxo;
- código de interface (HTML/CSS/componente);
- wireframe, mockup ou screenshot;
- especificação funcional da tela/interação.

Quando relevante para a avaliação, registre também (sem inventar): público/experiência, dispositivo/contexto de uso e objetivo principal da tarefa.

## Regras de parada

Pare e peça o contexto faltante (ou declare a limitação e aborte a análise do ponto afetado) quando:
1. Não houver artefato concreto da interface (apenas um pedido vago como "revise meu app").
2. Um achado depender de dado não fornecido (ex.: valores exatos de cor para contraste, comportamento após clique, estado de erro, público-alvo para avaliar jargão ou cultura).
3. Duas regras entrarem em tensão e o contexto necessário para escolher o lado (`TEN-XX`) não estiver presente.

Nunca invente tela, elemento, cor, comportamento, usuário ou requisito para preencher lacunas.

## Procedimento passo a passo

1. **Delimite o contexto e o modo:** identifique se o pedido é *auditoria/revisão* ou *projeto de nova tela/fluxo*, e liste os artefatos recebidos e o que não foi fornecido.
2. **Consulte apenas as referências pertinentes** (sob demanda):
   - Processo, escopo, personalidade e sistemas de valores: [`references/01-processo-e-escopo.md`](references/01-processo-e-escopo.md)
   - Hierarquia, ações, estética, minimalismo e menos bordas: [`references/02-hierarquia-e-minimalismo.md`](references/02-hierarquia-e-minimalismo.md)
   - Layout, escala de espaçamento, larguras e proximidade: [`references/03-layout-e-espacamento.md`](references/03-layout-e-espacamento.md)
   - Tipografia, leitura, linguagem familiar e tom de voz: [`references/04-tipografia-e-linguagem.md`](references/04-tipografia-e-linguagem.md)
   - Cor, contraste, profundidade/sombras e imagens/ícones: [`references/05-cor-profundidade-e-imagens.md`](references/05-cor-profundidade-e-imagens.md)
   - Consistência interna/externa, design system e quebra de convenção: [`references/06-consistencia-e-padroes.md`](references/06-consistencia-e-padroes.md)
   - Feedback, status, voltar, saídas, cancelamento e undo: [`references/07-feedback-controle-e-liberdade.md`](references/07-feedback-controle-e-liberdade.md)
   - Prevenção e recuperação de erros: [`references/08-prevencao-e-recuperacao-de-erros.md`](references/08-prevencao-e-recuperacao-de-erros.md)
   - Reconhecimento, eficiência/aceleradores, ajuda e estados vazios: [`references/09-reconhecimento-eficiencia-e-ajuda.md`](references/09-reconhecimento-eficiencia-e-ajuda.md)
   - Checklists por modo de trabalho: [`references/checklists.md`](references/checklists.md)
3. **Verifique tensões entre regras:** se duas diretrizes apontarem em direções opostas (ex.: minimalismo × densidade, consistência × quebra de convenção, feedback × não interromper fluxo), consulte [`references/conflitos-e-tensoes.md`](references/conflitos-e-tensoes.md) e decida com base no contexto explícito dos artefatos — nunca inventando regra nova.
4. **Use scripts apenas quando precisar de precisão determinística:**
   - **Contraste de cor (`COR-06`):** quando houver cores explícitas (`#RGB`, `#RRGGBB`, `rgb(...)` ou `hsl(...)`), execute [`scripts/contrast_check.py`](scripts/contrast_check.py) (texto normal ≥ 4,5:1; texto grande ≥ 3,0:1):
     ```bash
     python scripts/contrast_check.py --fg "#777777" --bg "#ffffff" --size normal
     python scripts/contrast_check.py --batch pares.json --json
     ```
   - **Validação de relatório:** ao salvar o relatório em arquivo ou em pipeline automatizado, valide a estrutura com [`scripts/validate_report.py`](scripts/validate_report.py):
     ```bash
     python scripts/validate_report.py relatorio.md
     ```
5. **Redija a saída no formato obrigatório** abaixo, citando IDs estáveis e fontes exatas.
6. **Revise antes de entregar:** confirme que não há placeholders, afirmações sem evidência ou regras inventadas.

## Formato obrigatório da saída

```markdown
## Contexto avaliado
Resumo objetivo da tela/fluxo, modo (auditoria ou projeto), artefatos analisados e público/objetivo quando informados.

## Achados

### ACH-01 — Título curto do problema ou recomendação
- **Severidade:** Crítica | Alta | Média | Baixa | Informativa
- **Regra/Fonte:** ID da regra (arquivo-fonte e seção/regra correspondente)
- **Evidência:** Trecho exato, elemento visual ou comportamento observado no artefato.
- **Recomendação:** Ação concreta e aplicável, respeitando os limites ("quando não usar") da regra.

## Tensões avaliadas
IDs `TEN-XX` aplicáveis e justificativa baseada no contexto, ou `Nenhuma tensão identificada neste escopo.`

## Lacunas e limitações
Dados ausentes que impediram avaliar algum critério, ou `Nenhuma lacuna relevante.`
```

Se não houver problemas em uma auditoria, escreva explicitamente `Nenhum achado.` dentro de `## Achados`.

## Exemplos mínimos

### Exemplo 1 — Caso ideal (auditoria de tela de login com código)
**Entrada:** Formulário de login com CSS (`color: #777777; background: #ffffff; font-size: 14px;`), botão primário e link "Excluir conta" em vermelho sólido grande, e erro de validação apenas em banner no topo.

**Saída esperada (resumo):**
- `ACH-01` — **Severidade:** Alta — **Regra/Fonte:** `COR-06` (`05-working-with-color.md`, Regra 7) — **Evidência:** `#777777` sobre `#ffffff` retorna `4.48:1` no `contrast_check.py` (falha `< 4,5:1` para 14px) — **Recomendação:** escurecer o texto até atingir ≥ 4,5:1.
- `ACH-02` — **Severidade:** Alta — **Regra/Fonte:** `HIE-09` (`02-hierarchy-is-everything.md`, Regra 9) — **Evidência:** "Excluir conta" com estilo sólido vermelho competindo com a ação principal — **Recomendação:** tratar como ação secundária/terciária e reservar o destaque vermelho para a confirmação.
- `ACH-03` — **Severidade:** Média — **Regra/Fonte:** `ERR-R01` (`9.md`, Regra 1) — **Evidência:** erro de campo exibido apenas no topo — **Recomendação:** mover a mensagem para junto do campo com ícone e texto.
- `Tensões avaliadas`: nenhuma aplicável. `Lacunas e limitações`: comportamento do botão Voltar e preservação dos campos não foram informados.

### Exemplo 2 — Caso de borda (pedido sem artefato suficiente)
**Entrada:** "Revise a UX do meu aplicativo e me diga o que melhorar."

**Ação correta (regra de parada):** Não gerar achados fictícios. Responder pedindo pelo menos um artefato concreto (descrição da tela/fluxo, código, wireframe ou screenshot) e, se aplicável, o objetivo principal e o público-alvo.
