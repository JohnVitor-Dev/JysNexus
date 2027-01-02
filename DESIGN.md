# DESIGN.md — JysNexus

Contexto de design da interface do JysNexus. Este documento descreve a identidade e as
convenções **já existentes** no app; a fonte de verdade dos tokens é
[`app/src/styles/tokens.css`](app/src/styles/tokens.css). Se algo divergir, prevalecem os
tokens e o código em `app/src/`.

## Plataforma, público e objetivo

- **Produto:** catálogo local desktop de ferramentas independentes, skills e MCPs, usados por
  humanos, agentes de IA ou ambos.
- **Plataformas:** Windows e Linux nativos (Tauri 2). Web é etapa futura.
- **Idioma da interface:** português (pt-BR); identificadores de código, schema e códigos de
  erro em inglês.
- **Tarefa principal:** encontrar, inspecionar, organizar e acionar ferramentas do catálogo
  com rapidez, sem esconder erros nem bloquear a interface.
- **Princípio de UI:** o app abre e mostra a lista mesmo com fichas inválidas ou pastas
  ausentes; problemas viram itens em "Problemas". Nenhuma ação que executa comando roda sem
  confirmação explícita mostrando o comando e o diretório.

## Personalidade visual

- **Tema escuro fixo** (`color-scheme: dark`), superfícies azul-acinzentadas profundas com
  destaque roxo.
- **Densa, sóbria e utilitária:** muita informação de catálogo em telas compactas, textos de
  UI pequenos (10–13px), hierarquia por peso, cor de texto e superfície, não por grandes
  variações de tamanho.
- **Detalhes contidos de profundidade:** sombras escuras suaves, brilho roxo discreto no
  fundo do shell e no ícone da marca, bordas finas de 1px.
- **Sem biblioteca pesada de UI:** componentes Svelte próprios; ícones de `lucide-svelte`;
  fonte Inter empacotada via `@fontsource/inter` (sem CDN).

## Tokens

Fonte: `app/src/styles/tokens.css`. Não altere valores sem revisar este documento e os
componentes que usam o token.

### Superfícies e bordas

| Token | Valor | Uso |
| --- | --- | --- |
| `--color-bg` | `#0f1117` | Fundo do app |
| `--color-bg-elevated` | `#131620` | Sidebar e diálogos |
| `--color-surface` | `#171a22` | Superfície padrão (topo de cards, inputs, botão secundário) |
| `--color-surface-2` | `#1e2230` | Superfície elevada (toasts, hovers, estados) |
| `--color-surface-3` | `#262b3b` | Terceira camada de superfície |
| `--color-surface-hover` | `#222737` | Hover de superfície |
| `--color-border` | `#2a2f3d` | Borda padrão |
| `--color-border-strong` | `#3a4054` | Borda de destaque, scrollbar, separadores fortes |

### Destaque roxo

| Token | Valor |
| --- | --- |
| `--color-accent` | `#8b5cf6` |
| `--color-accent-hover` | `#a78bfa` |
| `--color-accent-strong` | `#7c3aed` |
| `--color-accent-soft` | `rgba(139, 92, 246, 0.14)` |
| `--color-accent-ring` | `rgba(167, 139, 250, 0.55)` |

Uso: ação primária, item ativo da navegação, foco visível, marca, contadores de órfãos e
realces de seleção. O roxo é reservado para destaque e ação; não é cor de estado semântico.

### Texto

| Token | Valor | Uso |
| --- | --- | --- |
| `--color-text` | `#e8e9f0` | Texto principal |
| `--color-text-muted` | `#9aa0b4` | Texto secundário, ícones inativos, navegação |
| `--color-text-faint` | `#6f758a` | Texto terciário, metadados, rodapé |

### Semânticas e logs

| Token | Valor | Uso |
| --- | --- | --- |
| `--color-success` / `--color-success-soft` | `#34d399` / `rgba(52, 211, 153, 0.14)` | Sucesso, status pronto |
| `--color-warning` / `--color-warning-soft` | `#fbbf24` / `rgba(251, 191, 36, 0.14)` | Avisos, contador de problemas |
| `--color-danger` / `--color-danger-soft` | `#f87171` / `rgba(248, 113, 113, 0.14)` | Erros, ações destrutivas |
| `--color-info` / `--color-info-soft` | `#60a5fa` / `rgba(96, 165, 250, 0.14)` | Informação |
| `--color-stdout` | `#d7dbe8` | Saída padrão nos logs |
| `--color-stderr` | `#fca5a5` | Erro nos logs |
| `--color-system` | `#c4b5fd` | Mensagens de sistema nos logs |

Estados nunca dependem só de cor: avisos e erros usam ícone, rótulo ou texto além do matiz.

### Tipografia

| Token | Valor |
| --- | --- |
| `--font-sans` | `'Inter', ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif` |
| `--font-mono` | `'Cascadia Code', 'JetBrains Mono', 'Fira Code', Consolas, monospace` |

- Inter empacotada via `@fontsource/inter` nos pesos 400, 500, 600 e 700 (`app/src/main.ts`).
- Corpo base: `14px`, `line-height: 1.5`, `-webkit-font-smoothing: antialiased`.
- Tamanhos observados nos componentes (não há tokens de escala tipográfica):
  - textos de UI, botões, metadados e navegação: 10–13px;
  - títulos de seção e cabeçalhos de diálogo: 16–19px;
  - marca: 15px, peso 700, `letter-spacing: -0.02em`;
  - atalhos (`kbd`): 9–11px em `--font-mono`.
- Aumento de peso (500/600/700) é o principal diferenciador de hierarquia; títulos usam
  `letter-spacing` levemente negativo.

### Layout, raios, sombras e movimento

| Token | Valor |
| --- | --- |
| `--sidebar-width` | `248px` |
| `--sidebar-width-collapsed` | `64px` |
| `--topbar-height` | `64px` |
| `--radius-sm` | `6px` |
| `--radius-md` | `10px` |
| `--radius-lg` | `14px` |
| `--radius-full` | `999px` |
| `--shadow-sm` | `0 1px 2px rgba(0, 0, 0, 0.35)` |
| `--shadow-md` | `0 10px 30px rgba(0, 0, 0, 0.35)` |
| `--shadow-lg` | `0 24px 64px rgba(0, 0, 0, 0.5)` |
| `--shadow-accent` | `0 8px 24px rgba(124, 58, 237, 0.14)` |
| `--transition-fast` | `120ms ease` |
| `--transition-base` | `180ms ease` |

- **Sem tokens de espaçamento:** os componentes usam uma escala prática de 4–12px para
  gaps/paddings internos e 16–25px para seções; não há variável central para isso.
- **Shell:** `display: flex`, altura `100vh`, sidebar à esquerda e workspace à direita. O
  fundo do shell combina `--color-bg` com um brilho radial roxo discreto no canto superior
  direito. A sidebar tem um leve gradiente roxo no topo.
- **Sidebar recolhível:** largura 248px expandida, 64px recolhida; estado persistido na
  preferência `sidebar.collapsed`. Recolhida, mostra apenas ícones com `title`/`aria-label`.
- **Topbar:** altura de 64px (`--topbar-height`, e 56px em telas ≤ 620px); fundo translúcido com `backdrop-filter: blur(8px)`.
- **Breakpoints observados:** `≤ 960px` — sidebar vira trilho de ícones automaticamente;
  `≤ 620px` — topbar compacta e esconde rótulos; `≤ 560px` — diálogos viram folha inferior.
- **Foco visível:** `outline: 2px solid var(--color-accent-ring)` com `outline-offset: 2px`
  em todos os controles focáveis.
- **Movimento:** transições curtas (120–180ms). `prefers-reduced-motion: reduce` reduz
  animações e transições para 0.01ms em `app.css`.

## Componentes e padrões

- **Botões:** `.button` com variações `primary` (roxo `--color-accent-strong` `#7c3aed`, texto branco — 5,70:1) e
  `secondary` (superfície `--color-surface` / `--color-surface-2`); altura mínima 35–38px, raio `--radius-sm`/`--radius-md`, texto
  12px com peso 600. Botões de ícone usam alvo de 32–36px.
- **Navegação lateral (`App.svelte`):** sidebar recolhível (`248px` / `64px`) organizada em blocos:
  **Visões** (`Todas`, `Favoritas`, `Recentes` com contadores, além de `Catálogo Oficial` e `Onde está ativo` sempre acessíveis em 1 clique), **Tipos** (`App`, `CLI`, `MCP`, `Skill`, `Outro` com contadores),
  **Coleções** (lista clicável + ação `+` para `CollectionsDialog`) e **Manutenção** no rodapé (`Atualizar` quando houver versão disponível, `Problemas` com badge, `Órfãos`
  junto de `Problemas` apenas quando houver, `Preferências` abrindo o diálogo modal existente, `Atalhos de teclado`, `Recolher menu` e exibição discreta da versão `v{appVersion}`).
  Item ativo usa `--color-accent-soft`, borda roxa suave e filete interno roxo à esquerda (`inset 2px 0`).
- **Topbar:** breadcrumb clicável (`Catálogo` ou `Catálogo / Nome da ferramenta`), rótulo contextual para as páginas (`Catálogo`, `Catálogo Oficial`, `Onde está ativo`, `Problemas`, `Órfãos`), gatilho de busca global (`Ctrl K`)
  e ação primária única `+ Adicionar ferramenta`.
- **Tela inicial (`Catalog.svelte`):** cabeçalho compacto da visão ativa, faixa compacta **Retomar** (somente na visão `Todas`
  quando sem busca nem filtros, combinando favoritas e recentes sem duplicatas), barra de filtro local (`Filtrar nesta visão…`)
  com seletor de ordenação (`Nome (A–Z)`, `Status`, `Tipo`, `Recentes`) e painel expansível de filtros (`Usuário`, `Status`, `Tag` e `Mostrar arquivadas`) preservados ao entrar e voltar do detalhe, cards enxutos com bordas reduzidas (incluindo badge `Pasta ausente` quando `!tool.pathExists` e badge discreto `Ativa (N)` quando há integrações ativas no projeto) e
  estados vazios distintos (catálogo vazio com CTA primário `Adicionar ferramenta` + ações secundárias `Explorar Catálogo Oficial` e `Importar em lote`; busca sem resultado com `Limpar filtros`).
- **Catálogo Oficial (`OfficialStore.svelte`):** visão dedicada acessível em *Visões* (`Catálogo Oficial`) para navegar pelas ferramentas e skills curadas do autor (`tools/catalog.json`), com busca por texto, chips horizontais por categoria (`Todas` + categorias do índice), badges de `Destaque`, `Instalada` e `Atualização vX → vY`, ação `Atualizar` com confirmação segura (staging/rollback) quando houver nova versão, ação secundária `Abrir no catálogo` quando já instalada e ação primária `Instalar localmente` abrindo modal de confirmação que exibe o destino exato (pasta padrão `<pasta de dados do JysNexus>/installed-tools/<categoria>/<id>` ou pasta escolhida via `Escolher pasta…`) e informa que nenhum `jys.json` será criado dentro da pasta instalada.
- **Onde está ativo (`IntegrationsView.svelte`):** matriz global acessível em *Visões* (`Onde está ativo`) com barra de **Projeto de destino** (projetos recentes, `Trocar projeto…` e `Usar padrão`), listando ferramentas com capacidades MCP/Skill e registros órfãos do ledger, com contadores de integrações ativas e com atenção, filtros por agente (`Todos`, `OpenCode`, `GitHub Copilot`, `Cursor`, `Claude Code`, `Agentes (.agents)`) e por estado (`Todas`, `Ativas`, `Com atenção`), ações diretas de aplicar/instalar/remover e `Limpar órfão` com diálogo de confirmação explícito e atalho `Abrir ferramenta`.
- **Página da ferramenta (`ToolDetail.svelte`) e Logs (`ToolLogsPanel.svelte`):** ação primária única no cabeçalho (prioridade `Rodar` > `Abrir` > `Instalar`),
  demais ações como secundárias, cópia rápida de ID (`Copiar ID`) e caminho da pasta (`Copiar pasta`) com feedback imediato, atalhos de ambiente (`Abrir pasta`, `Abrir no editor`, `Abrir terminal`), banner de pasta ausente com ação direta `Relocalizar pasta…`, menu `⋯` agrupando `Editar ficha` (para fontes `external`), `Copiar jys.json` e
  `Remover do catálogo` (destaque vermelho apenas na confirmação modal, com alerta e opção explícita de desativar integrações ativas antes de remover), e leitura Markdown limitada a `68ch` nos parágrafos. Na confirmação de execução de comandos, exibe o executável fixo, campo editável de argumentos com botão `Restaurar padrão`, chips de argumentos recentes do histórico e pré-visualização completa do comando + `cwd` (sempre sem shell). Na seção de integrações, exibe o **Projeto de destino** ativo e cobre os 5 agentes de IA preservando os rótulos claros por agente e ocultando ações MCP indisponíveis (`Indisponível` para Claude Code e Agentes `.agents`). Na aba **Organização**, inclui indicador de alterações pendentes, sugestões clicáveis de tags existentes e links clicáveis em `Usa`/`Usada por`. Na aba **Logs**, inclui seletor de **Histórico** (até 50 execuções recentes com data/hora, ação, status e código de saída) e botão **Copiar logs** em texto puro.
- **Adicionar / Editar ferramenta (`AddToolDialog.svelte`) e Importação em lote (`BatchImportDialog.svelte`):** formulário em 2 camadas (Pasta com inspeção automática ao escolher/colar/Enter ou arrastar pasta na janela +
  Identidade mínima visível; `Detalhes opcionais` e `Ações opcionais` em acordeões com rótulos em pt-BR e validação inline de JSON MCP), com acesso direto a `Importar em lote…`. `BatchImportDialog.svelte` inspeciona subpastas imediatas de uma pasta raiz (até 200 candidatas), marca se possuem `jys.json`, `README` ou `SKILL.md`, permite selecionar/desmarcar e editar `Nome`, `Id` e `Tipo` antes de catalogar em lote sem escrever nas pastas.
- **Problemas (`Problems.svelte`):** exibe resumo de erros/avisos e ações práticas por código: para `missing_path`, oferece `Relocalizar pasta…` e `Remover do catálogo` (com confirmação explícita); para erros de ficha/leitura/duplicata (`read_error`, `invalid_json`, `schema_error`, `legacy_schema_v1`, `missing_manifest`, `duplicate_id`, `missing_docs`), oferece `Abrir pasta` e `Ver ferramenta` quando aplicável.
- **Preferências (`PreferencesDialog.svelte`):** além dos atalhos externos (`shortcut.editor.argv` e `shortcut.terminal.argv`, com presets em 1 clique e botão `Escolher executável…`) e verificação de atualizações, inclui a seção **Pastas vigiadas** (lista e adicionar/remover até 16 pastas) e **Backup e portabilidade** (`Exportar backup…` e `Importar backup…` com resumo prévio de ferramentas, pastas vigiadas, coleções, caminhos ausentes/conflitantes e escolha explícita entre `Mesclar` e `Substituir`).
- **Busca rápida (`CommandPalette.svelte`):** diálogo modal aberto por `Ctrl+K`/`Cmd+K`;
  navegação por `↑`/`↓`, `Enter` abre, `Ctrl+O` abre a pasta da ferramenta selecionada, `Esc` fecha; busca ferramentas, coleções e ações (incluindo `Importar ferramentas em lote`, `Ir para Catálogo Oficial`, `Ir para Onde está ativo`, `Abrir Preferências` e `Verificar atualizações`); origem do
  resultado é exibida; o item ativo recebe `aria-selected` e destaque visual (borda e
  gradiente roxo suave).
- **Diálogos (`ModalFrame.svelte`):** `<dialog>` modal com `aria-modal`, cabeçalho fixo,
  botão de fechar com rótulo acessível, fundo `rgba(5,7,12,.82)` com blur, largura máxima
  600px, raio 16px, sombra `--shadow-lg`. `Esc` fecha; foco é preso no diálogo
  (`trapFocus`) e devolvido ao elemento anterior ao fechar.
- **Toasts (`App.svelte`):** região fixa no canto inferior direito, `aria-live="polite"`,
  duração de 5s, cor de borda por tipo (`success`, `error`, `info`); erros usam
  `role="alert"`.
- **Estados de tela:** carregando (spinner + texto, `role="status"`), erro de carga
  (`role="alert"` + "Tentar novamente"), ferramenta não encontrada (ação "Voltar ao
  catálogo") e estados vazios com orientação/ação dentro do catálogo.
- **Logs:** exibidos como texto puro em fonte mono, nunca como HTML; cores distintas para
  stdout, stderr e sistema.
- **Markdown:** documentação e notas são renderizadas com `marked` + sanitização
  (`dompurify`), sem HTML arbitrário.
- **Formulários:** `accent-color: var(--color-accent)`; foco visível global; botões
  desabilitados com `cursor: not-allowed`.

## Navegação por teclado

Atalhos globais (`App.svelte`), documentados no próprio app em "Atalhos de teclado"
(`KeyboardHelp.svelte`):

| Atalho | Ação |
| --- | --- |
| `Ctrl+K` / `Cmd+K` | Abrir/fechar busca rápida |
| `Ctrl+,` / `Cmd+,` | Abrir/fechar preferências |
| `Ctrl+Shift+R` / `Cmd+Shift+R` | Reescanear catálogo |
| `?` | Abrir ajuda de atalhos (quando não se está digitando) |
| `g`, depois `h` | Voltar ao catálogo (janela de 900ms) |
| `Esc` | Fechar diálogo, busca ou ajuda |
| `↑` / `↓` | Navegar resultados da busca |
| `Enter` | Abrir item selecionado na busca |
| `Tab` / `Shift+Tab` | Foco preso dentro de diálogos abertos |

Regras: atalhos de letra são ignorados enquanto o foco está em `input`, `textarea`,
`select` ou conteúdo editável; todo controle tem foco visível; diálogos devolvem o foco ao
gatilho de origem.

## Acessibilidade e contraste

Razões verificadas com o script de contraste para os pares mais usados:

| Par | Razão | Situação |
| --- | --- | --- |
| `--color-text` `#e8e9f0` sobre `--color-bg` `#0f1117` | 15.59:1 | Passa (texto normal) |
| `--color-text-muted` `#9aa0b4` sobre `--color-surface` `#171a22` | 6.68:1 | Passa (texto normal) |
| `--color-accent-hover` `#a78bfa` sobre `--color-bg` `#0f1117` | 6.93:1 | Passa (texto normal) |
| `--color-text-faint` `#6f758a` sobre `--color-surface` `#171a22` | 3.80:1 | **Abaixo de 4,5:1** — restrito a detalhes puramente decorativos; rótulos e metadados legíveis usam `--color-text-muted` |
| Branco `#ffffff` sobre `--color-accent-strong` `#7c3aed` (botão primário) | 5.70:1 | Passa (texto normal) |

Demais garantias: foco visível global, `aria-label` em botões de ícone, `aria-current` na
navegação, regiões `aria-live` para toasts, foco preso e restaurável em diálogos, respeito a
`prefers-reduced-motion` e rótulos textuais acompanhando ícones sempre que há espaço.

## Restrições e convenções

- Preserve `app/src/styles/tokens.css`; mudanças de cor, tipografia ou layout devem passar
  pelos tokens.
- Não introduza biblioteca pesada de UI; use Svelte 5 com runes e `lucide-svelte`.
- Não use CDN para fontes, ícones ou assets.
- Textos da UI em pt-BR, centralizados quando repetidos.
- Toda chamada ao backend fica em `app/src/lib/api.ts`; componentes não chamam `invoke`
  diretamente.
- Markdown sempre sanitizado; logs sempre como texto, nunca HTML.
- A interface nunca bloqueia: varredura, banco e leitura de arquivos rodam fora da thread da
  UI; execuções são assíncronas e logs chegam por eventos em lote.
- Erros de uma ferramenta nunca derrubam o app.
- Confirmação explícita antes de executar comandos ou alterar configurações, mostrando o
  comando exato e o diretório de trabalho.

## Lacunas conhecidas

- Não há tokens dedicados de escala de espaçamento nem de tamanhos tipográficos em `tokens.css` (embora os componentes principais já sigam escala enxuta).
- Não há verificação nativa de layout no Linux neste host Windows.
