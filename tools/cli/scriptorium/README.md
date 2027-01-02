# Scriptorium

Converte PDFs em Markdown, exporta imagens e separa o resultado em capítulos; o processamento é local e não acessa a rede.

```bash
python -m pip install -r tools/scriptorium/requirements.txt
python tools/scriptorium/scriptorium.py
```

Sem argumentos, abre um seletor de arquivos. Também aceita PDFs e pastas:

```bash
python tools/scriptorium/scriptorium.py livro.pdf outra-pasta/
python tools/scriptorium/scriptorium.py --recursivo --sobrescrever livro.pdf
python tools/scriptorium/scriptorium.py --separar livro/livro.md
python tools/scriptorium/scriptorium.py --help
```

Para cada PDF, cria a pasta `nome/` ao lado do PDF com `nome.md` e, se houver imagens, `nome_images/` com links relativos (e `nome_capitulos/` ao usar `--separar`), deixando apenas o PDF fora da pasta. Não substitui saídas existentes sem `--sobrescrever`; erros em um arquivo não interrompem o lote.

**OCR:** páginas escaneadas só são reconhecidas se Tesseract e os dados de idioma necessários já estiverem instalados localmente. Sem eles, o script avisa e preserva as imagens, mas não extrai o texto dessas páginas. Não baixa dependências nem modelos durante a conversão.

**Testes:** `python -m unittest discover -s tools/scriptorium/tests`
