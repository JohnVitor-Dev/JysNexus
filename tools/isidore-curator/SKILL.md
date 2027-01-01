---
name: isidore-curator
description: Cria ou atualiza uma skill a partir de conhecimento extraído de PDFs. Use quando o usuário pedir para transformar um livro/PDF em skill, extrair regras de capítulos, montar uma skill com base em material de referência ou delegar capítulos a workers independentes. Não use para criar skill sem material-fonte designado, para tarefas fora da produção de uma skill ou para ler pastas do projeto que não sejam a pasta de conteúdo designada.
---

# isidore-curator

Skill de escopo fechado que transforma **material designado** (PDF ou capítulos já extraídos) em uma **skill nova**, passando por workers independentes por capítulo e por um passo final de consolidação com modelo mais forte.

## Escopo

- **Faz:** extrai capítulos de um PDF com o Scriptorium, delega cada capítulo a um worker independente para gerar notas de regras, consolida as notas em um pacote de skill (`SKILL.md`, `references/`, `scripts/`) e entrega um relatório para aprovação.
- **Não faz:** não inventa regras fora do material, não altera nem apaga o material original, não lê pastas do projeto fora da pasta de conteúdo designada, não faz merge e não usa a skill criada sem aprovação explícita do usuário.

## Regras invioláveis

1. **Pasta designada apenas:** leia somente a pasta de conteúdo indicada pelo usuário. Não explore outras pastas do projeto (exceto a pasta de saída da skill criada e o próprio diretório desta skill).
2. **Nada de invenção:** toda regra da skill criada deve existir no material-fonte. Não acrescente conteúdo, exemplos ou justificativas que não estejam no material.
3. **Material original intacto:** não apague, mova nem altere o PDF, os capítulos, as imagens ou as notas originais.
4. **Fiel ao material:** diga somente o que está no material; ignore propaganda, opinião sem justificativa e marketing.
5. **Somente capítulos:** os workers analisam apenas os arquivos de capítulo. Arquivos auxiliares (capa, copyright, sumário, índice, sobre o autor, contracapa, prefácio etc.) ficam de fora e entram no relatório como descartados.
6. **Imagens sob demanda:** só abra uma imagem quando a legenda/caption indicar que ela é importante para a regra. Ler todas as imagens é caro e proibido por padrão.
7. **Modelo barato nos capítulos, modelo forte no final:** workers de capítulo usam o modelo mais barato disponível; o passo que junta tudo usa o modelo mais forte disponível.
8. **Sem merge e sem uso antes da aprovação:** workers não fazem commit nem merge; a skill criada não é usada nem integrada até o usuário aprovar o relatório.
9. **Um único commit no final, só da skill:** somente depois que a skill tiver sido criada e validada (e aprovada pelo usuário) é feito o commit final, contendo **apenas a skill criada**. Nunca commite o PDF, o Markdown convertido, as imagens, os capítulos ou as notas da extração. Nenhum worker commita.

## Critérios de entrada e regras de parada

Para começar, precisa existir:

- a pasta de conteúdo designada (com o PDF ou com os capítulos já extraídos);
- o objetivo da skill a ser criada (tema/nome) ou autorização para derivá-lo do material;
- um destino para a skill criada (padrão: `tools/<nome-da-skill>/` no projeto, quando aplicável).

Pare e peça ao usuário quando:

- não houver pasta de conteúdo designada ou ela não existir;
- o PDF não puder ser extraído (dependências ausentes, OCR indisponível, saída existente sem autorização para sobrescrever);
- o material não contiver regras/princípios aplicáveis suficientes para formar uma skill;
- houver conflito sobre o nome, destino ou escopo da skill criada.

Nunca preencha lacunas inventando regras, fontes ou páginas.

## Fluxo obrigatório

### 1. Extrair capítulos com o Scriptorium

Use o Scriptorium embarcado em [`scripts/scriptorium.py`](scripts/scriptorium.py); os comandos, saídas e códigos de erro estão em [`references/03-scriptorium.md`](references/03-scriptorium.md). Os comandos abaixo assumem a pasta desta skill como diretório atual; na raiz do projeto, prefixe os caminhos com `tools/isidore-curator/`.

```bash
python -m pip install -r scripts/requirements.txt
python scripts/scriptorium.py "<caminho-do-pdf>/<nome>.pdf"
python scripts/scriptorium.py --separar "<caminho-do-pdf>/<nome>/<nome>.md"
```

Isso gera `<pasta-do-pdf>/<nome>/<nome>.md`, `<nome>_images/` e, com `--separar`, `<nome>_capitulos/*.md`. Se os capítulos já existirem, reutilize-os sem sobrescrever. Não altere o PDF original.

### 2. Selecionar apenas os capítulos

Liste os arquivos de capítulo com [`scripts/chapter_files.py`](scripts/chapter_files.py) e confira contra o sumário. Só siga com os capítulos; os demais `.md` são registrados como descartados.

```bash
python scripts/chapter_files.py "<pasta>/<nome>_capitulos" --json
```

### 3. Criar um worker independente por capítulo

- Um worker por arquivo de capítulo, **em paralelo**, cada um com contexto mínimo e a tarefa completa de [`references/02-worker-capitulos.md`](references/02-worker-capitulos.md).
- Cada worker recebe **apenas** o seu arquivo de capítulo, o contexto mínimo (objetivo da skill, pasta de notas, regras invioláveis) e a tarefa. Não envie outros capítulos nem notas de outros workers.
- Use o **modelo mais barato** disponível/permitido no ambiente para os workers de capítulo.
- Saída obrigatória de cada worker: `nome_do_pdf/notas/<nome-do-arquivo>.md`, ou seja, `<pasta-do-pdf>/<nome>/notas/<nome-do-arquivo-de-capítulo>.md`, com as seis informações por regra (regra; quando usar; quando não usar; exemplo certo; exemplo errado; fonte).
- Cada worker escreve **somente o seu arquivo de saída**, não faz commit nem merge, e reporta **somente o caminho gerado**.

### 4. Esperar, validar e tratar falhas

- Espere todos os workers terminarem.
- Valide as notas com [`scripts/validate_notes.py`](scripts/validate_notes.py). Ausência de arquivo, notas vazias ou estrutura inválida contam como falha.
- Se um worker falhar, **reabra a tarefa dele uma vez**. Se falhar de novo, avise o usuário, siga sem ele e registre a falha no relatório.

```bash
python scripts/validate_notes.py "<pasta-do-pdf>/<nome>/notas" --json
```

### 5. Consolidar com o modelo mais forte

Com todas as notas válidas prontas, use o **modelo mais forte** disponível para ler todas as notas e montar a skill. O passo final:

1. lê todas as notas antes de escrever;
2. segue as instruções de criação de skill em [`references/01-criacao-de-skills.md`](references/01-criacao-de-skills.md);
3. monta o pacote no destino combinado (padrão `tools/<nome-da-skill>/`), com `SKILL.md`, `references/` e `scripts/` apenas quando houver automação determinística necessária;
4. mantém em cada regra a fonte (arquivo de capítulo e página/trecho) vinda das notas;
5. registra contradições entre notas em `references/conflitos-e-tensoes.md` da skill criada (ou na seção equivalente) sem escolher um lado por conta própria nem inventar resolução;
6. não inclui nada que não esteja nas notas (exceto instruções operacionais de uso da própria skill criada);
7. usa exemplos mínimos curtos (caso ideal e caso de borda) quando ajudarem a ancorar o estilo.

Seu próprio passo final não faz commit, não faz merge nem executa a skill criada.

### 6. Relatório e aprovação

Entregue o relatório no formato de [`references/04-relatorio-e-regras.md`](references/04-relatorio-e-regras.md), contendo obrigatoriamente:

- arquivos processados (capítulos e notas geradas);
- quantas regras foram extraídas;
- contradições encontradas;
- o que ficou de fora e por quê;
- o que sugere revisar primeiro.

**Pare e espere a aprovação do usuário antes de qualquer merge e antes de usar a skill criada.** O único commit do fluxo é o commit final, feito somente depois que a skill estiver criada, validada e aprovada; ele deve conter apenas a skill criada, sem PDF, materiais de extração ou notas.

## Exemplos mínimos

### Exemplo 1 — Caso ideal (livro com capítulos numerados)

**Entrada:** pasta `conteudo/` com `meu-livro.pdf` e pedido "crie uma skill de processo de revisão a partir deste livro".

**Ação:** extrai com `scriptorium.py` + `--separar`, seleciona apenas os capítulos (ignora capa, sumário, índice), dispara um worker barato por capítulo gerando `conteudo/meu-livro/notas/<capitulo>.md`, espera todos, valida, consolida com modelo forte em `tools/processo-de-revisao/`, e entrega o relatório pedindo aprovação.

### Exemplo 2 — Caso de borda (falha repetida de um worker)

**Entrada:** um capítulo falha duas vezes ao gerar notas (arquivo vazio/inválido).

**Ação correta:** avisar o usuário qual capítulo falhou, continuar a consolidação sem ele, registrar a lacuna no relatório ("o que ficou de fora e por quê") e não inventar as regras desse capítulo.
