# Exemplo CLI

Ferramenta de demonstração da interface `cli`: um script Python que imprime uma saudação
configurável por argumentos declarados no `jys.json`.

## Uso no JysNexus

Na aba **Executar**, o formulário é montado a partir de `interfaces.cli.args`:

| Argumento | Flag | Tipo | Padrão | Descrição |
| --- | --- | --- | --- | --- |
| `nome` | `--nome` | string | `mundo` | Nome a cumprimentar. |
| `maiusculas` | `--maiusculas` | boolean | `false` | Exibe a saudação em maiúsculas. |
| `vezes` | `--vezes` | string | — | Quantas vezes repetir a saudação. |

O core monta o `argv` final e executa `python main.py` (Windows) ou `python3 main.py`
(Linux) sem shell. A primeira execução exige confirmação humana vinculada ao hash do
manifesto.

## Uso direto

```bash
python main.py --nome Ana --maiusculas --vezes 2
```

Saída:

```text
OLÁ, ANA!
OLÁ, ANA!
```

## Permissões

Nenhuma.

## Requisitos

Python 3.11+ (informativo; o JysNexus não instala dependências na v1).
