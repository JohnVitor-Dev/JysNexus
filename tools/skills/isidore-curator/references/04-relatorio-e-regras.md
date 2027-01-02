# Regras gerais e relatório final

## Seleção de capítulos e descartes

- Processe apenas os capítulos. Use `scripts/chapter_files.py` para listar e separar os arquivos de capítulo dos arquivos auxiliares; confira pelo sumário do livro quando houver dúvida.
- Arquivos auxiliares (capa, copyright, sumário, índice, sobre o autor, contracapa, prefácio, etc.) não viram notas e entram em "o que ficou de fora e por quê".
- Dentro dos capítulos, ignore propaganda, opinião sem justificativa e marketing. Registre esses descartes no relatório quando forem relevantes.
- Imagens sem legenda/caption que indique importância não são abertas; registre no relatório que foram ignoradas por custo/regra.
- Workers que falharam duas vezes entram em "o que ficou de fora e por quê".

## Regras de conduta

- Olhe apenas para a pasta de conteúdo designada; não leia outras pastas do projeto.
- Não invente regras que não estejam nos materiais.
- Não apague nem altere os materiais originais.
- Não adicione conteúdo adicional aos materiais: diga somente o que realmente está no material.
- Espere a aprovação do usuário antes de qualquer merge e antes de usar a skill criada.
- Workers não fazem commit. O único commit do fluxo é o commit final, feito somente quando a skill tiver sido criada, validada e aprovada, contendo apenas a skill criada.
- Nunca commite o PDF original, o Markdown convertido, as imagens, os capítulos nem as notas geradas na extração; esses materiais ficam fora do commit.

## Formato obrigatório do relatório final

```markdown
# Relatório — <nome-da-skill> (<nome-do-pdf>)

## Arquivos processados
| Arquivo de capítulo | Notas geradas | Regras extraídas | Status |
| --- | --- | --- | --- |
| ... | .../notas/....md | N | concluído / falhou 2x / ignorado |

Total de capítulos processados: N
Total de regras extraídas: N

## Contradições encontradas
- <regra/arquivo A × regra/arquivo B> — <descrição objetiva da contradição e onde está registrada na skill criada>
- Ou: Nenhuma contradição identificada entre as notas.

## O que ficou de fora e por quê
- <arquivo auxiliar> — <não é capítulo>
- <imagem> — <sem legenda que indique importância>
- <conteúdo> — <propaganda / opinião sem justificativa / marketing>
- <capítulo> — <worker falhou duas vezes após reabertura>
- Ou: Nada ficou de fora além dos arquivos auxiliares listados.

## O que sugiro revisar primeiro
1. <ponto de maior risco ou impacto, com arquivo/regra de referência>
2. ...
```

## Regras do relatório

- Todos os números devem vir das notas validadas por `scripts/validate_notes.py` (ou da consolidação final, se houver recorte justificado).
- "Arquivos processados" inclui os capítulos e as notas geradas; arquivos ignorados podem aparecer em "o que ficou de fora e por quê".
- Contradições devem apontar os arquivos/regras envolvidos, sem propor resolução inventada.
- A sugestão de revisão deve indicar o que revisar primeiro e por quê, com base no material.
- Encerrar com a pergunta de aprovação: aguardar aprovação antes de merge e antes de usar a skill criada.
