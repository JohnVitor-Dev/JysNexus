# Scriptorium

Converte PDFs em Markdown, exporta imagens e separa o resultado em capítulos; o processamento é local e não acessa a rede.

```bash
python -m pip install -r tools/scriptorium/requirements.txt
python tools/scriptorium/pdf_to_markdown.py
```

Sem argumentos, abre um seletor de arquivos. Também aceita PDFs e pastas:

```bash
python tools/scriptorium/pdf_to_markdown.py livro.pdf outra-pasta/
python tools/scriptorium/pdf_to_markdown.py --recursivo --sobrescrever livro.pdf
python tools/scriptorium/pdf_to_markdown.py --separar livro.md
python tools/scriptorium/pdf_to_markdown.py --help
```

Para cada PDF, cria `nome.md` e, se houver imagens, `nome_images/` com links relativos. Não substitui saídas existentes sem `--sobrescrever`; erros em um arquivo não interrompem o lote.

**OCR:** páginas escaneadas só são reconhecidas se Tesseract e os dados de idioma necessários já estiverem instalados localmente. Sem eles, o script avisa e preserva as imagens, mas não extrai o texto dessas páginas. Não baixa dependências nem modelos durante a conversão.

**Testes:** `python -m unittest discover -s tools/scriptorium/tests`
