# Exemplo Skill

Ferramenta de demonstração da interface `skill`: uma skill para agentes de IA, com o
conteúdo em `SKILL.md` e frontmatter YAML (`name` igual ao `id` e `description`).

## O que demonstra

- `interfaces.skill.entry` apontando para `SKILL.md`.
- `commands: {}` — a ferramenta não executa processo; apenas orienta o agente.
- Ativação cria um link/junction da pasta `tools/exemplo-skill` em
  `.opencode/skills/exemplo-skill` (OpenCode) ou `.github/skills/exemplo-skill`
  (Copilot), sem copiar nem alterar os arquivos de origem.

## Conteúdo da skill

O agente deve inspecionar uma pasta de projeto e devolver um resumo curto (objetivo,
stack, estrutura e riscos) sem modificar arquivos.

## Permissões

`filesystem:read` — declarativa na v1; a skill apenas lê a estrutura do projeto.

## Uso no JysNexus

Abra o detalhe da ferramenta, vá em **Agentes** e ative a skill para o agente desejado.
A desativação remove apenas o link criado pelo JysNexus; se o caminho tiver sido trocado
por uma pasta real, o app reporta conflito e não apaga nada.
