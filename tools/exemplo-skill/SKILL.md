---
name: exemplo-skill
description: Orienta o agente a inspecionar a estrutura de uma pasta de projeto e produzir um resumo curto, sem alterar arquivos.
---

# Exemplo Skill

Use esta skill quando o pedido for **entender ou resumir** um projeto antes de mudar
qualquer coisa.

## Passos

1. Liste os arquivos relevantes da pasta indicada, ignorando `node_modules/`, `target/`,
   `dist/` e `.git/`.
2. Identifique a stack e os pontos de entrada (por exemplo `package.json`, `Cargo.toml`,
   `pyproject.toml`, `README.md`).
3. Produza um resumo com:
   - objetivo aparente do projeto;
   - tecnologias e comandos principais;
   - estrutura em até dez linhas;
   - riscos ou lacunas visíveis.
4. Não crie, edite nem remova arquivos durante esta skill.

## Limites

- A skill declara a permissão `filesystem:read`; ela não deve escrever arquivos nem
  acessar a rede.
- Se a pasta indicada não existir, informe o caminho testado e pare.

## Exemplo de saída

```text
Projeto: JysNexus
Stack: Tauri 2 (Rust) + Svelte 5 + TypeScript
Entradas: app/src/main.ts, src-tauri/src/main.rs, crates/core/src/lib.rs
Riscos: validação nativa em Linux ainda não executada neste ambiente.
```
