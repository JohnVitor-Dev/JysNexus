# Checklists Acionáveis

Checklists derivados exclusivamente das regras consolidadas em `references/`. Use apenas os blocos relevantes ao tipo de revisão ou projeto: o bloco 1 atende ao modo **auditar**; o bloco 2 ao modo **criar**; o modo **redesenhar** aplica o bloco 1 antes e o bloco 2 depois.

## 1. Auditoria Rápida de Tela ou Fluxo Existente (modo auditar)
- [ ] **Hierarquia (`HIE-01`–`HIE-09`):** Primário, secundário e terciário distintos por cor/peso (não só tamanho)? Uma ação primária clara por área, sem botões destrutivos roubando foco?
- [ ] **Minimalismo útil (`HIE-11`, `HIE-13`):** Há ruído removível? Há contexto ou explicação faltando (efeito HelloBar)? Todo elemento e espaço vazio têm propósito?
- [ ] **Espaçamento e layout (`LAY-01`–`LAY-07`):** Medidas dentro de escala consistente? Larguras contidas ao necessário? Mais espaço entre grupos do que dentro de cada grupo?
- [ ] **Tipografia (`TIP-01`–`TIP-09`):** Poucos tamanhos em `px`/`rem`? Linhas corridas entre 45–75 caracteres? Baselines alinhadas em tamanhos mistos? Números alinhados à direita em tabelas?
- [ ] **Linguagem e mundo real (`TIP-10`–`TIP-12`):** Linguagem familiar ao público? Siglas explicadas antes? Ordem lógica de passos e avisos? Tom de voz consistente?
- [ ] **Cor e contraste (`COR-06`, `COR-07`):** Razão de contraste verificada (≥ 4,5:1 texto normal, ≥ 3:1 texto grande)? Nenhuma informação depende só de cor?
- [ ] **Imagens e ícones (`IMG-02`–`IMG-04`):** Texto sobre foto com contraste estabilizado? Sem ícones pequenos ampliados ou grandes/screenshots reduzidos demais? Imagens de usuário em proporção fixa?
- [ ] **Consistência (`CON-01`–`CON-05`):** Padrões internos mantidos (posição de ações, cantos, nomes)? Convenções externas respeitadas ou quebra justificada? Ícones distinguíveis?
- [ ] **Status e controle (`FDB-01`–`FDB-05`, `CTL-01`–`CTL-03`):** Feedback imediato e progresso quando necessário? Mudanças com consequência comunicadas antes? Voltar recua um passo real (overlay = fechar)? Saídas visíveis? Undo descobrível?
- [ ] **Erros (`ERR-P01`–`ERR-P05`, `ERR-R01`–`ERR-R06`):** Erros perto da origem, redundantes (não só cor), sem culpar, sem código técnico e com saída construtiva? Dados preservados?
- [ ] **Reconhecimento, eficiência e ajuda (`REC-01`–`REC-03`, `EFI-01`–`EFI-04`, `AJU-01`–`AJU-03`):** Opções visíveis? Ícones não universais rotulados? Caminho rápido não substitui o guiado? Ajuda contextual dispensável? Estado vazio com CTA e sem filtros inúteis?

## 2. Projeto de Nova Tela ou Fluxo (modo criar)
- [ ] Começou pela funcionalidade concreta antes da casca/navegação (`PRO-01`)?
- [ ] Explorou em baixa fidelidade / escala de cinza antes de cor, fonte e sombra (`PRO-02`)?
- [ ] Definiu a menor versão útil implementável agora (`PRO-03`, `PRO-04`)?
- [ ] Escolheu personalidade explícita e consistente com persona/cultura (`PRO-05`, `HIE-14`, `CON-01`)?
- [ ] Definiu sistemas de valores antes de ajustar detalhe por detalhe: escala tipográfica, espaçamento, paleta 100–900 em HSL, ~5 níveis de sombra (`PRO-06`, `LAY-02`, `TIP-01`, `COR-02`, `PRO-COR-02`)?
- [ ] Projetou primeiro em largura reduzida (~400px) se responsivo (`LAY-04`)?
- [ ] Projetou o estado vazio quando há conteúdo do usuário (`AJU-03`)?
- [ ] Planejou caminhos para iniciante e para uso repetido/experiente (`EFI-01`, `EFI-04`)?

## 3. Formulários e Tratamento de Erros
- [ ] Rótulos presentes e próximos dos campos (mais espaço entre pares do que entre rótulo e input) (`HIE-06`, `LAY-07`)?
- [ ] Campos obrigatórios marcados de forma consistente (`CON-05`)?
- [ ] Restrições úteis onde há regra objetiva (ex.: volta ≥ ida) (`ERR-P02`)?
- [ ] Formatação flexível e automática para telefone/data/números; sem reformatar senha (`ERR-P04`)?
- [ ] Defaults sensatos e sugestões contextuais onde houver repetição/catálogo (`ERR-P03`)?
- [ ] Sem erro prematuro ao sair de campo vazio durante exploração (`ERR-R02`)?
- [ ] Mensagem junto ao campo com ícone + texto + borda/contraste (não só cor) (`ERR-R01`)?
- [ ] Linguagem humana, sem código técnico, sem culpar/humor, com próximo passo concreto (`ERR-R03`)?
- [ ] Dados preenchidos preservados após falha de validação (`ERR-R04`)?
- [ ] Se houver correção provável, oferecida em poucos cliques (`ERR-R05`)?
- [ ] Se voltar quebrar estado, há aviso com opção de cancelar retorno (`CTL-01`)?

## 4. Acessibilidade Visual e Cor
- [ ] Texto normal (< ~18px) ≥ 4,5:1 — validado com `scripts/contrast_check.py` (`COR-06`)?
- [ ] Texto grande ≥ 3:1 — validado com `scripts/contrast_check.py` (`COR-06`)?
- [ ] Texto suave sobre fundo colorido usa tom da mesma matiz (não cinza nem opacidade baixa) (`HIE-04`)?
- [ ] Estados, métricas, erros e séries de gráfico não dependem só de cor (`COR-07`, `ERR-R01`)?
- [ ] Texto sobre imagem possui overlay, contraste reduzido, colorização ou `text-shadow` difuso (`IMG-02`)?
- [ ] Aumento de peso não está mascarando contraste insuficiente de texto (`HIE-08`)?

## 5. Verificação de Tensões e Qualidade da Saída
- [ ] Qualquer conflito entre regras aplicáveis foi registrado com base em `conflitos-e-tensoes.md`?
- [ ] Nenhum dado de tela, usuário ou requisito foi inventado; lacunas listadas explicitamente?
- [ ] Cada achado tem ID, severidade válida, regra/fonte exata, evidência e recomendação concreta?
- [ ] Relatório validado (quando em arquivo ou pipeline) com `scripts/validate_report.py`?
