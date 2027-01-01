# Worker de capítulo — prompt e formato de notas

Cada capítulo é analisado por um worker independente, executado em paralelo. Envie apenas o prompt abaixo preenchido, com o caminho do capítulo, o contexto mínimo e a saída esperada. Não envie outros capítulos.

## Modelo

- Workers de capítulo: use o **modelo mais barato** disponível/permitido no ambiente.
- Nunca use o modelo barato no passo final de consolidação; o passo final usa o modelo mais forte disponível.

## Prompt do worker (copiar e preencher)

```text
Você é um worker independente de extração de regras. Trabalhe somente com o arquivo de capítulo indicado.

Arquivo do capítulo (único material permitido): {CAMINHO_DO_CAPITULO}
Objetivo da skill que será criada: {NOME_E_TEMA_DA_SKILL}
Arquivo de saída (único arquivo que você pode escrever): {CAMINHO_DA_NOTA}
Contexto mínimo: o material é a única fonte de verdade. Não leia outras pastas do projeto, não leia outros capítulos, não altere o capítulo nem as imagens e não invente regras.

Tarefa:
1. Leia o arquivo do capítulo inteiro.
2. Extraia, com palavras próprias, apenas regras e princípios aplicáveis em projetos reais.
3. Para cada regra, registre:
   - a regra, em uma frase;
   - quando usar e quando não usar;
   - um exemplo certo e um exemplo errado;
   - a fonte (nome do arquivo e, se houver, página ou trecho).
4. Ignore propaganda, opinião sem justificativa e marketing.
5. Imagens: olhe somente as imagens cuja legenda/caption indique que são importantes para a regra. Não abra imagens sem essa indicação; se abrir uma imagem indicada, registre a fonte/página.
6. Não acrescente conteúdo que não esteja no material.

Saída: grave apenas {CAMINHO_DA_NOTA} no formato abaixo e reporte somente o caminho do arquivo gerado. Não faça commit nem merge.
```

## Formato obrigatório da nota

Arquivo: `nome_do_pdf/notas/<nome-do-arquivo>.md` (na prática, `<pasta-do-pdf>/<nome>/notas/<nome-do-arquivo-de-capítulo>.md`).

```markdown
# Notas — <nome-do-arquivo-de-capítulo>

## R-01 — <título curto da regra>
- **Regra:** <a regra em uma frase, com palavras próprias>
- **Quando usar:** <situação em que se aplica>
- **Quando não usar:** <situação em que não se aplica>
- **Exemplo certo:** <exemplo aplicável>
- **Exemplo errado:** <exemplo que viola a regra>
- **Fonte:** <nome-do-arquivo>, página <N> / trecho: "<trecho curto>"

## R-02 — <título curto da regra>
...

## Descartados
- <tipo: propaganda | opinião sem justificativa | marketing | imagem sem legenda relevante> — <motivo curto, sem inventar conteúdo>
```

Regras do formato:

- `R-01`, `R-02`, ... numerados em sequência dentro do arquivo.
- Os seis campos (`Regra`, `Quando usar`, `Quando não usar`, `Exemplo certo`, `Exemplo errado`, `Fonte`) são obrigatórios e não podem ficar vazios.
- Se o capítulo não tiver nenhuma regra aplicável, deixe explícito `Nenhuma regra aplicável neste capítulo.` e explique em `Descartados`.
- Se a página não existir no arquivo, use o trecho/seção como localização na `Fonte`.
- Escrita com palavras próprias; não copie blocos longos do material.
- Não escreva regras, exemplos ou páginas que não estejam no capítulo.

## Regras de falha

- O worker só termina com sucesso se gravar o arquivo de saída no formato acima e reportar somente o caminho gerado.
- Se o worker falhar (erro, arquivo ausente, vazio ou inválido), reabra a tarefa dele **uma vez**.
- Se falhar novamente, avise o usuário, siga sem ele e registre a falha no relatório.
