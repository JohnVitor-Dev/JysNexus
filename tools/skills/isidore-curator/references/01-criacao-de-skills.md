# Criação de skills — instruções de referência

Use estas orientações no passo final (consolidação) para montar a skill criada. Nem tudo se aplica a todo caso: encaixe apenas o que fizer sentido para o material e para a skill resultante.

## 1. Estrutura mínima que não quebra

Organize a skill como um diretório pequeno e previsível:

```text
minha-skill/
├── SKILL.md          # Frontmatter (nome/descrição) + procedimento
├── references/       # Tabelas, checklists, exemplos curtos
└── scripts/          # Automação determinística (validações, parsers)
```

- **Frontmatter claro no `SKILL.md`:** defina nome e gatilho de ativação sem ambiguidade.
- **Separação de responsabilidades:** deixe no `SKILL.md` apenas o quando usar, o passo a passo e o formato final. Mova documentação longa para `references/`.
- **Scripts para o que exige precisão:** cálculos, formatação rígida ou checagem de schema devem rodar em código, não "no olho" do modelo.
- Só crie `scripts/` se houver automação determinística realmente necessária ao uso da skill criada.

## 2. Como escrever instruções que o agente segue

- **Escopo fechado:** uma skill por job (ex.: revisar PR, gerar migration, padronizar commit). Skills genéricas demais disputam ativação com outras.
- **Critério de entrada e saída:** diga o que precisa existir antes de rodar e qual o formato exato esperado (campos obrigatórios, markdown, JSON, limites).
- **Regras de parada:** explicite o que fazer quando faltar dado ou houver conflito (pedir contexto, abortar, não inventar).
- **Exemplos mínimos (1 ou 2):** mostre o caso ideal e um caso de borda curto para ancorar estilo.

## 3. Fidelidade ao material

- Toda regra da skill criada deve vir das notas extraídas dos capítulos.
- Preserve a fonte de cada regra (arquivo de capítulo e, se houver, página ou trecho).
- Não invente regras, exemplos, justificativas ou páginas.
- Não adicione conteúdo que não esteja no material.
- Contradições encontradas entre capítulos/notas devem ser registradas explicitamente, sem resolução inventada.
- O que foi ignorado (propaganda, opinião sem justificativa, marketing, imagens sem legenda relevante) não deve entrar como regra.
