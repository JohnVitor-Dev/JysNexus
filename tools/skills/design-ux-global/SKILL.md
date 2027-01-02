---
name: design-ux-global
description: Audita, cria ou redesenha interfaces (telas, fluxos, formulários, componentes, wireframes, screenshots, código de UI ou especificações) com foco em design visual e usabilidade. Use quando o usuário pedir avaliação de UX/UI, auditoria heurística, criação de uma tela ou fluxo novo, redesenho de tela existente, ou análise de hierarquia, espaçamento, tipografia, cor/contraste, profundidade, imagens, consistência, feedback, controle, prevenção/recuperação de erros ou ajuda. Não use para decisões de backend, infraestrutura, arquitetura de código sem impacto visual/interativo ou tarefas fora de design e UX.
---

# design-ux-global

Skill global de escopo fechado para **auditar, criar ou redesenhar interfaces** usando apenas as regras consolidadas em [`references/`](references/). Funciona em qualquer projeto; não assume plataforma, público, identidade visual ou tokens de um projeto específico.

## Escopo

- **Faz:** avalia, orienta e propõe hierarquia visual, minimalismo útil, layout/espaçamento, tipografia, linguagem do usuário, cor/contraste, profundidade, imagens, consistência, feedback/status, controle/liberdade, prevenção/recuperação de erros, reconhecimento, eficiência, ajuda e estados vazios.
- **Não faz:** não inventa requisitos de produto, personas, telas, regras de design ou contexto ausente; não decide regras de negócio, banco de dados, APIs ou arquitetura interna; não aplica regras fora do conjunto consolidado em `references/`.

## Contexto obrigatório antes de agir

1. **Leia `DESIGN.md` na raiz do projeto, se existir.** Use o que estiver registrado ali: plataforma, público, cores, tokens, tipografia, escala de espaçamento, componentes, restrições e convenções do projeto.
2. **Se `DESIGN.md` não existir (ou estiver incompleto), levante o contexto a partir do código e dos artefatos do projeto** (tokens, CSS, componentes, telas, configurações de plataforma).
3. **Pergunte apenas o que faltar** e for necessário para a tarefa. Não presuma nem invente dados do projeto.
4. **Nunca crie `DESIGN.md` sem que o usuário peça explicitamente.** Se o arquivo não existir, apenas use o contexto levantado e registre as lacunas na saída.

## Modos de trabalho

Identifique o modo pelo pedido do usuário (na dúvida, pergunte):

- **auditar:** avaliar uma tela, fluxo ou interface existente e apontar problemas com base nas regras.
- **criar:** projetar uma tela ou fluxo novo.
- **redesenhar:** auditar uma tela/fluxo existente e, em seguida, criar a nova versão.

Cada modo tem procedimento e saída próprios. O **formato de achados com severidade é exclusivo do modo auditar** (e da etapa de auditoria do modo redesenhar); não use esse formato como saída de criação.

## Critérios de entrada e regras de parada

Para **auditar** ou **redesenhar**, precisa existir pelo menos um artefato concreto da interface existente: descrição textual da tela/fluxo, código de UI, wireframe/mockup/screenshot ou especificação funcional.

Para **criar**, precisa existir pelo menos uma descrição da tela/fluxo ou funcionalidade desejada e, quando relevante, o objetivo principal e o público.

Pare e peça o contexto faltante (ou declare a limitação e aborte o ponto afetado) quando:
1. Não houver artefato/descrição suficiente para o modo escolhido (ex.: "revise meu app" ou "faça uma tela" sem nenhum escopo).
2. Um achado ou decisão depender de dado não fornecido (ex.: valores exatos de cor, comportamento após clique, estado de erro, público-alvo para avaliar jargão/cultura, identidade visual existente).
3. Duas regras entrarem em tensão e o contexto necessário para escolher o lado (`TEN-XX`) não estiver presente.

Nunca invente tela, elemento, cor, comportamento, usuário, requisito ou regra de design para preencher lacunas.

## Referências (consultar sob demanda)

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
- Tensões entre regras: [`references/conflitos-e-tensoes.md`](references/conflitos-e-tensoes.md)

Sempre que duas diretrizes apontarem em direções opostas (ex.: minimalismo × densidade, consistência × quebra de convenção, feedback × não interromper fluxo), consulte `references/conflitos-e-tensoes.md` e decida com base no contexto explícito — nunca inventando regra nova.

## Scripts de precisão

Use apenas quando precisar de cálculo ou validação determinística:

- **Contraste de cor (`COR-06`):** quando houver cores explícitas (`#RGB`, `#RRGGBB`, `rgb(...)` ou `hsl(...)`), execute [`scripts/contrast_check.py`](scripts/contrast_check.py) (texto normal ≥ 4,5:1; texto grande ≥ 3,0:1):
  ```bash
  python scripts/contrast_check.py --fg "#777777" --bg "#ffffff" --size normal
  python scripts/contrast_check.py --batch pares.json --json
  ```
- **Validação do relatório de auditoria:** ao salvar a saída do modo auditar (ou a etapa de auditoria do redesenhar) em arquivo ou pipeline automatizado, valide a estrutura com [`scripts/validate_report.py`](scripts/validate_report.py):
  ```bash
  python scripts/validate_report.py relatorio.md
  ```

## Modo 1 — auditar

1. Leia `DESIGN.md`/código conforme a seção de contexto e liste os artefatos recebidos e o que não foi fornecido.
2. Consulte apenas as referências pertinentes ao escopo auditado.
3. Verifique tensões aplicáveis em `references/conflitos-e-tensoes.md`.
4. Redija a saída no formato obrigatório de auditoria abaixo, citando IDs estáveis das regras e fontes exatas.
5. Revise antes de entregar: sem placeholders, afirmações sem evidência ou regras inventadas.

### Formato de saída — auditar

```markdown
## Contexto avaliado
Resumo objetivo da tela/fluxo, modo (auditoria), artefatos analisados, contexto do DESIGN.md/código e público/objetivo quando informados.

## Achados

### ACH-01 — Título curto do problema ou recomendação
- **Severidade:** Crítica | Alta | Média | Baixa | Informativa
- **Regra/Fonte:** ID da regra e referência da skill (ex.: `COR-06`, `references/05-cor-profundidade-e-imagens.md`; inclua a fonte original quando houver)
- **Evidência:** Trecho exato, elemento visual ou comportamento observado no artefato.
- **Recomendação:** Ação concreta e aplicável, respeitando os limites ("quando não usar") da regra.

## Tensões avaliadas
IDs `TEN-XX` aplicáveis e justificativa baseada no contexto, ou `Nenhuma tensão identificada neste escopo.`

## Lacunas e limitações
Dados ausentes que impediram avaliar algum critério, ou `Nenhuma lacuna relevante.`
```

Se não houver problemas, escreva explicitamente `Nenhum achado.` dentro de `## Achados`.

## Modo 2 — criar

Siga o processo nesta ordem e **pare para a escolha do usuário antes de detalhar/implementar**:

1. **Contexto:** leia `DESIGN.md` se existir; senão levante do código; pergunte só o que faltar. Nunca crie `DESIGN.md` sem pedido.
2. **Entender o usuário e a tarefa principal:** registre o público/contexto e o objetivo principal da tela/fluxo, sem inventar.
3. **Definir navegação e hierarquia:** proponha a estrutura de navegação e a hierarquia de conteúdo/ações com base nas regras pertinentes.
4. **Identidade visual:**
   - **Se o projeto já tem identidade visual definida** (em `DESIGN.md`, tokens, código ou design system): preserve cores, tipografia, escala de espaçamento, componentes e restrições existentes.
   - **Se não tem identidade visual definida:** proponha paleta, tipografia e escala de espaçamento a partir das regras de `references/05-cor-profundidade-e-imagens.md`, `04-tipografia-e-linguagem.md` e `03-layout-e-espacamento.md`, justificando cada escolha com o ID da regra.
5. **Duas opções em esboço:** apresente duas opções distintas de solução em baixo detalhe (esboço textual/estrutural), com trade-offs e regras aplicadas. **Espere a escolha do usuário** antes de avançar.
6. **Após a escolha, detalhar os estados:** descreva os estados vazio, carregando, erro e sucesso aplicáveis à tela/fluxo, com base nas regras de `07-feedback-controle-e-liberdade.md`, `08-prevencao-e-recuperacao-de-erros.md` e `09-reconhecimento-eficiencia-e-ajuda.md`.
7. **Implementar somente se o usuário pedir.** Se não pedir, entregue a especificação detalhada.
8. **Revisar com os checklists:** aplique os blocos pertinentes de `references/checklists.md` e registre o resultado da revisão.

### Formato de saída — criar

**Etapa 1 — Proposta inicial (entregue e aguarde a escolha):**

```markdown
## Contexto e identidade
Origem do contexto (DESIGN.md encontrado? o que veio do código? o que foi perguntado), plataforma, público e restrições. Identidade existente preservada ou proposta de paleta, tipografia e escala de espaçamento com IDs de regra.

## Usuário e tarefa principal
Público, objetivo principal e critérios de sucesso da tarefa, sem inventar dados.

## Navegação e hierarquia
Estrutura de navegação e hierarquia de conteúdo/ações propostas, com regras aplicadas.

## Opções em esboço
### Opção A — Nome
Esboço estrutural, vantagens, custos e IDs de regra aplicados.

### Opção B — Nome
Esboço estrutural, vantagens, custos e IDs de regra aplicados.

## Escolha necessária
Pergunta objetiva para o usuário escolher a Opção A, a Opção B ou pedir ajustes. Aguardar a resposta antes de detalhar ou implementar.
```

**Etapa 2 — Após a escolha do usuário:**

```markdown
## Solução escolhida
Opção escolhida e ajustes solicitados.

## Especificação detalhada
Layout, componentes, conteúdo e decisões com IDs de regra.

## Estados
- **Vazio:** ...
- **Carregando:** ...
- **Erro:** ...
- **Sucesso:** ...

## Implementação
Feita (somente se pedida) ou declaração de que apenas a especificação foi entregue.

## Revisão com checklists
Blocos de `references/checklists.md` aplicados, itens atendidos e pendências.
```

## Modo 3 — redesenhar

1. Execute primeiro o **Modo 1 — auditar** sobre a interface existente, incluindo o formato de achados e a verificação de tensões.
2. Em seguida, execute o **Modo 2 — criar** para a nova versão, respeitando o mesmo processo (contexto/`DESIGN.md`, usuário e tarefa, navegação/hierarquia, identidade existente preservada ou proposta, duas opções em esboço e espera pela escolha, estados, implementação só se pedida e revisão com checklists).

### Formato de saída — redesenhar

```markdown
## Parte 1 — Auditoria da interface atual
[Saída do modo auditar: Contexto avaliado, Achados, Tensões avaliadas, Lacunas e limitações.]

## Parte 2 — Proposta de redesenho
[Etapa 1 do modo criar: Contexto e identidade, Usuário e tarefa principal, Navegação e hierarquia, Opções em esboço, Escolha necessária.]
```

Após o usuário escolher uma opção, entregue a Etapa 2 do modo criar (Solução escolhida, Especificação detalhada, Estados, Implementação e Revisão com checklists).

## Exemplos mínimos

### Exemplo 1 — Caso ideal (auditoria de tela de login com código)
**Entrada:** Formulário de login com CSS (`color: #777777; background: #ffffff; font-size: 14px;`), botão primário e link "Excluir conta" em vermelho sólido grande, e erro de validação apenas em banner no topo.

**Saída esperada (resumo):**
- `ACH-01` — **Severidade:** Alta — **Regra/Fonte:** `COR-06` (`references/05-cor-profundidade-e-imagens.md`) — **Evidência:** `#777777` sobre `#ffffff` retorna `4.48:1` no `contrast_check.py` (falha `< 4,5:1` para 14px) — **Recomendação:** escurecer o texto até atingir ≥ 4,5:1.
- `ACH-02` — **Severidade:** Alta — **Regra/Fonte:** `HIE-09` (`references/02-hierarquia-e-minimalismo.md`) — **Evidência:** "Excluir conta" com estilo sólido vermelho competindo com a ação principal — **Recomendação:** tratar como ação secundária/terciária e reservar o destaque vermelho para a confirmação.
- `ACH-03` — **Severidade:** Média — **Regra/Fonte:** `ERR-R01` (`references/08-prevencao-e-recuperacao-de-erros.md`) — **Evidência:** erro de campo exibido apenas no topo — **Recomendação:** mover a mensagem para junto do campo com ícone e texto.
- `Tensões avaliadas`: nenhuma aplicável. `Lacunas e limitações`: comportamento do botão Voltar e preservação dos campos não foram informados.

### Exemplo 2 — Caso de borda (pedido sem artefato suficiente)
**Entrada:** "Revise a UX do meu aplicativo e me diga o que melhorar."

**Ação correta (regra de parada):** Não gerar achados fictícios. Responder pedindo pelo menos um artefato concreto (descrição da tela/fluxo, código, wireframe ou screenshot) e, se aplicável, o objetivo principal e o público-alvo.
