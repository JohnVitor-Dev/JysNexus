# pdf-to-markdown

Ferramenta Python independente para converter livros PDF em Markdown usando
**PyMuPDF4LLM**, com extração de imagens para uma subpasta ao lado de cada PDF.

- Funciona sozinha, sem o JysNexus e sem interface própria.
- A conversão é **offline**: não baixa modelos, fontes, pacotes nem acessa a rede.
- Nunca executa JavaScript, ações ou conteúdo embutido no PDF.
- Processa páginas em blocos para reduzir o uso de memória em livros grandes.
- Um PDF inválido/corrompido/criptografado não derruba o lote: vira erro
  acionável no resumo e os demais arquivos continuam.

## Instalação (uma única vez)

Requisitos: **Python 3.11+** e, para o diálogo gráfico sem argumentos, o
`tkinter` da biblioteca padrão (no Windows vem com o Python; no Linux costuma
ser o pacote do sistema `python3-tk`).

```bash
cd tools/pdf-to-markdown
python -m pip install -r requirements.txt
```

`requirements.txt` instala `pymupdf4llm`, que traz `PyMuPDF` e `tabulate`.
Essa é a única instalação de pacotes Python necessária. O conversor em si não
instala nada e não usa rede.

### OCR offline (opcional, mas necessário para páginas escaneadas)

O OCR automático só usa um **Tesseract já instalado no computador** e os dados
de idioma (`*.traineddata`) já presentes localmente. A ferramenta **nunca**
baixa o Tesseract nem os dados de idioma.

Para habilitar localmente, fora da conversão:

1. Instale o Tesseract OCR pelo gerenciador de pacotes do sistema ou pelo
   instalador local (no Windows, o instalador usual é o do projeto UB-Mannheim;
   no Debian/Ubuntu, `tesseract-ocr` e `tesseract-ocr-por`/`tesseract-ocr-eng`).
2. Garanta os dados de idioma necessários, por exemplo `por.traineddata` e
   `eng.traineddata`, na pasta `tessdata` da instalação.
3. Deixe `tesseract` no `PATH` **ou** defina a variável de ambiente
   `TESSDATA_PREFIX` apontando para a pasta `tessdata`.

Por padrão o conversor tenta os idiomas `por+eng`. Se só um deles estiver
instalado, usa o disponível e registra um aviso; se nenhum estiver, as páginas
sem texto útil ficam marcadas no Markdown e no resumo com os números exatos
das páginas, o motivo e o passo a passo para habilitar o OCR localmente.

## Uso

### Sem argumentos

```bash
python pdf_to_markdown.py
```

Abre o diálogo padrão do sistema para escolher um ou mais PDFs. Se o diálogo
não estiver disponível (por exemplo, `tkinter` ausente ou sessão sem display),
o comando explica e retorna código `2`, sem travar; use então a linha de comando.

### Linha de comando

```bash
python pdf_to_markdown.py livro.pdf
python pdf_to_markdown.py "Meu Livro.pdf" outro.pdf
python pdf_to_markdown.py pasta/de/livros
python pdf_to_markdown.py --recursivo pasta/de/livros
python pdf_to_markdown.py --sobrescrever livro.pdf
python pdf_to_markdown.py --sem-ocr livro.pdf
python pdf_to_markdown.py --idioma-ocr por+eng --paginas-por-bloco 5 livro.pdf
python pdf_to_markdown.py --help
```

Opções:

| Opção | Efeito |
| --- | --- |
| `PDF_OU_DIRETORIO ...` | Um ou mais arquivos PDF ou diretórios. Diretórios buscam `*.pdf` (maiúsculas/minúsculas) sem entrar em subpastas, salvo `--recursivo`. Caminhos duplicados são ignorados. |
| `--recursivo` | Inclui subpastas ao receber diretórios. |
| `--sobrescrever` | Autoriza substituir explicitamente um Markdown e/ou a pasta de imagens já existentes. Sem esta opção, qualquer saída existente é preservada e vira conflito. |
| `--sem-ocr` | Desliga o OCR automático; páginas sem texto útil ficam como aviso explícito. |
| `--idioma-ocr IDIOMAS` | Idiomas do Tesseract separados por `+` (padrão: `por+eng`). Só usa dados locais. |
| `--paginas-por-bloco N` | Quantas páginas o PyMuPDF4LLM processa por vez (padrão: `10`). |
| `--versao` | Mostra a versão. |
| `-h`, `--help` | Mostra a ajuda em português. |

Também é possível tornar o script executável diretamente em sistemas Unix:
`./pdf_to_markdown.py livro.pdf` (o arquivo tem `#!/usr/bin/env python3`).

## Saída

Para cada PDF `/caminho/Livro.pdf`, a saída fica ao lado dele:

```text
/caminho/Livro.md
/caminho/Livro_images/                      (somente se houver imagens extraídas)
/caminho/Livro_images/pagina-001-imagem-01.png
/caminho/Livro_images/pagina-001-imagem-02.png
```

- O Markdown preserva a ordem das páginas e traz marcadores
  `<!-- Página N de M -->` para cada página.
- Metadados disponíveis (`title`, `author`, `subject`, `keywords`, `creator`,
  `producer`, datas) são incluídos no cabeçalho; se houver sumário (TOC) no PDF,
  ele vira uma seção `## Sumário` e orienta os títulos detectados.
- O texto, o layout e as tabelas vêm do `PyMuPDF4LLM` (`force_text=True`). Como
  a versão legada do `PyMuPDF4LLM` pode ignorar linhas de texto desenhadas
  dentro de áreas de imagem, uma extração complementar com PyMuPDF preserva
  esse texto digital no Markdown sem duplicar o que já foi extraído.
- Imagens e gráficos são extraídos pelo `PyMuPDF4LLM` para arquivos PNG
  separados. O Markdown recebe referências relativas, com barras `/` e
  delimitadas por `<...>` para funcionar com espaços e Unicode:

  ```markdown
  ![Imagem 1 da página 3](<Livro_images/pagina-003-imagem-01.png>)
  ```

- Páginas sem texto útil (escaneadas ou baseadas em imagens) recebem OCR
  automático quando o Tesseract local está disponível. Se o OCR não estiver
  disponível ou não reconhecer texto, a página permanece no Markdown com um
  bloco de aviso visível e aparece no resumo com o número exato da página.
- Páginas realmente vazias recebem `> *Página vazia (sem texto nem imagens).*`
  e são listadas no resumo.
- Um PDF sem páginas gera apenas o cabeçalho com um aviso.
- PDFs criptografados/protegidos por senha, inválidos, corrompidos ou que não
  sejam PDF retornam erro por arquivo; não há adivinhação de senha.

### Proteção contra sobrescrita

Sem `--sobrescrever`, se `/caminho/Livro.md` **ou** `/caminho/Livro_images`
já existirem (mesmo que a pasta esteja vazia), a conversão daquele PDF não
altera nada e retorna conflito. Com `--sobrescrever`, o Markdown é substituído
e a pasta de imagens inteira é trocada pela nova geração (arquivos antigos
dessa pasta deixam de existir). A troca é feita com arquivos temporários e
rollback: se a gravação falhar (por exemplo, sem permissão de escrita), a saída
antiga é preservada e o lote continua.

### Nomes repetidos, espaços e Unicode

- Cada saída fica na mesma pasta do respectivo PDF, então dois PDFs com o mesmo
  nome em pastas diferentes não colidem.
- Espaços e caracteres Unicode são preservados nos nomes dos arquivos e das
  pastas; as imagens têm nomes ASCII previsíveis (`pagina-NNN-imagem-NN.png`).
- Se duas entradas distintas gerarem exatamente o mesmo caminho de Markdown, a
  segunda vira erro de conflito de nome no resumo, sem sobrescrever a primeira.
- A mesma entrada repetida na linha de comando é processada uma única vez.

## Códigos de saída

| Código | Significado |
| --- | --- |
| `0` | Todos os arquivos solicitados foram convertidos (podem existir avisos, incluindo páginas sem OCR ou vazias). |
| `1` | Pelo menos um arquivo/entrada falhou (PDF inválido, corrompido, criptografado, sem permissão, diretório sem PDFs etc.). Os demais arquivos do lote foram processados. |
| `2` | Uso ou entrada inválidos, ou diálogo gráfico indisponível sem argumentos. |
| `3` | Somente conflitos de sobrescrita (saída existente sem `--sobrescrever`). |

O resumo final lista, por arquivo, o status, os caminhos absolutos de entrada e
saída, páginas, imagens, páginas com OCR/sem OCR, páginas vazias e todos os
avisos e erros acionáveis.

## Limitações conhecidas

- **OCR totalmente offline depende do computador.** Sem Tesseract e dados de
  idioma instalados localmente, não há como reconhecer texto em imagens sem
  baixar modelos; nesses casos as páginas afetadas ficam explicitamente sem
  OCR no Markdown e no relatório. A ferramenta não afirma conversão perfeita.
- O OCR automático é aplicado a páginas sem texto útil. Em páginas mistas com
  texto digital suficiente e imagens que contenham texto rasterizado, o texto
  digital é preservado, mas o texto dentro da imagem não é OCR-izado.
- A extração de imagens é feita por renderização das regiões no DPI padrão do
  PyMuPDF4LLM (150 dpi), gerando PNG; não é uma cópia binária do fluxo original
  embutido no PDF.
- A qualidade do layout/tabelas depende do PyMuPDF4LLM e da estrutura do PDF;
  PDFs escaneados podem ter ordem de leitura e reconhecimento imperfeitos.
- Não há suporte a senha de PDF nem extração de texto de PDFs criptografados.
- O diálogo gráfico depende de `tkinter`; em ambientes sem interface use a CLI.

## Testes

Os testes são locais, sem rede e sem usar livros/PDFs existentes: eles geram
PDFs sintéticos com PyMuPDF (texto, imagens, tabela, página vazia, página
escaneada, inválido, corrompido, criptografado, sem páginas, Unicode/espaços).

Da raiz do repositório:

```bash
python -m unittest discover -s tools/pdf-to-markdown/tests -v
```

Ou dentro desta pasta:

```bash
python -m unittest discover -s tests -v
```

Verificação de sintaxe:

```bash
python -m py_compile pdf_to_markdown.py tests/test_pdf_to_markdown.py
```
