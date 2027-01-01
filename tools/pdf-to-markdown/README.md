# PDF para Markdown

Converte PDFs em Markdown e exporta imagens; o processamento é local e não acessa a rede.

```bash
python -m pip install -r tools/pdf-to-markdown/requirements.txt
python tools/pdf-to-markdown/pdf_to_markdown.py
```

Sem argumentos, abre um seletor de arquivos. Também aceita PDFs e pastas:

```bash
python tools/pdf-to-markdown/pdf_to_markdown.py livro.pdf outra-pasta/
python tools/pdf-to-markdown/pdf_to_markdown.py --recursivo --sobrescrever livro.pdf
python tools/pdf-to-markdown/pdf_to_markdown.py --help
```

Para cada PDF, cria `nome.md` e, se houver imagens, `nome_images/` com links relativos. Não substitui saídas existentes sem `--sobrescrever`; erros em um arquivo não interrompem o lote.

**OCR:** páginas escaneadas só são reconhecidas se Tesseract e os dados de idioma necessários já estiverem instalados localmente. Sem eles, o script avisa e preserva as imagens, mas não extrai o texto dessas páginas. Não baixa dependências nem modelos durante a conversão.

**Testes:** `python -m unittest discover -s tools/pdf-to-markdown/tests`
