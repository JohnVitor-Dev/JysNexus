# Exemplo App

Ferramenta de demonstração da interface `app`: uma tela própria, escrita em HTML/CSS/JS e
executada dentro de um iframe sandbox do JysNexus.

## O que demonstra

- `interfaces.app.entry` apontando para `ui/index.html`.
- Tela autocontida, sem rede e sem dependências externas.
- Interatividade local: adicionar tarefas, concluir, remover e acompanhar o progresso.

## Permissões

Nenhuma. A tela não acessa rede, arquivos do host nem o contexto do aplicativo.

## Desenvolvimento

Edite `ui/index.html` e recarregue a aba **Tela** no detalhe da ferramenta. O HTML é servido
pelo protocolo `jys-app` da casca Tauri, restrito à pasta desta ferramenta.
