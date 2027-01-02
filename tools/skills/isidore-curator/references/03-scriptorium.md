# Scriptorium — como usar

O Scriptorium é o conversor offline de PDF para Markdown com extração de imagens e separação de capítulos. A cópia desta skill fica em [`../scripts/scriptorium.py`](../scripts/scriptorium.py).

## Dependência (uma vez)

```bash
python -m pip install -r scripts/requirements.txt
```

Requer Python 3 e `pymupdf4llm`. A conversão é offline e nunca baixa modelos, fontes ou pacotes.

## Converter um PDF

```bash
python scripts/scriptorium.py caminho/do/livro.pdf
```

Saída (ao lado do PDF):

```text
<pasta-do-pdf>/
└── livro/
    ├── livro.md              # Markdown completo (com marcadores de página)
    ├── livro_images/         # imagens extraídas (quando houver), com links relativos
    └── livro_capitulos/      # criado somente com --separar
```

Vários PDFs ou pastas em lote:

```bash
python scripts/scriptorium.py --recursivo pasta_de_livros/
python scripts/scriptorium.py --sobrescrever livro.pdf
python scripts/scriptorium.py --sem-ocr livro.pdf
python scripts/scriptorium.py --help
```

Sem argumentos, tenta abrir um seletor gráfico de arquivos; prefira passar os caminhos explicitamente.

## Separar em capítulos

```bash
python scripts/scriptorium.py --separar "<pasta-do-pdf>/livro/livro.md"
```

- Usa o sumário (`## Sumário`) do Markdown gerado.
- Cria `<pasta-do-pdf>/livro/livro_capitulos/` ao lado do Markdown.
- Cada capítulo vira um arquivo `NN-<titulo-em-slug>.md`, incluindo também itens de nível 1 do sumário que não são capítulos (capa, copyright, sumário, índice, sobre o autor, contracapa, prefácio etc.). A filtragem do que é capítulo é feita depois, com `chapter_files.py`.
- Sem `--sobrescrever`, uma pasta de capítulos já existente não é substituída (código de saída 3).

## Códigos de saída

| Código | Significado |
| --- | --- |
| `0` | Sucesso (pode haver avisos) |
| `1` | Uma ou mais falhas (ex.: PDF inválido, erro de separação, dependência ausente) |
| `2` | Uso/entrada inválidos ou diálogo indisponível |
| `3` | Saída existente sem `--sobrescrever` |

## Regras de uso nesta skill

- Não sobrescreva saídas existentes sem autorização explícita do usuário; reutilize os capítulos já extraídos quando presentes.
- Não altere o PDF original nem os arquivos gerados.
- Erros em um arquivo não interrompem o lote; verifique o resumo e os códigos de saída.
- OCR: páginas escaneadas só são reconhecidas se Tesseract e os idiomas necessários estiverem instalados localmente. Sem eles, o script avisa e preserva as imagens, mas não extrai o texto dessas páginas; registre a limitação no relatório quando ocorrer.
- Não leia imagens durante a extração; os workers só abrem imagem quando a legenda/caption indicar que é importante.

## Testes do Scriptorium (opcional, no repositório de origem)

```bash
python -m unittest discover -s tools/scriptorium/tests
```
