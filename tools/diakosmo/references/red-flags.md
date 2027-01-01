# Checklist de sinais de alerta

Use os itens abaixo como lente interna de diagnóstico durante implementação, revisão, refatoração e planejamento. Corretude e segurança sempre vêm primeiro; não imprima esta lista como formulário nem reporte itens ausentes. Mencione apenas sinais realmente presentes e descreva seu efeito observável antes de propor uma mudança. O livro trata sinais como indícios para examinar o design e comparar alternativas.

## Sinais derivados do livro

### Fronteiras e abstrações

- [ ] **Vazamento de informação:** a mesma decisão ou conhecimento de implementação aparece em mais de uma unidade. Fonte: `09-5-information-hiding-and-leakage.md`, pp. 45–47.
- [ ] **Decomposição temporal:** as unidades foram separadas pela ordem das etapas, embora compartilhem conhecimento ou decisões. Fonte: `09-5-information-hiding-and-leakage.md`, pp. 46–47.
- [ ] **Interface sobrecarregada:** detalhes internos ou opções raras tornam o uso comum mais difícil. Fonte: `09-5-information-hiding-and-leakage.md`, pp. 50–53.
- [ ] **Mistura de geral e específico:** mecanismo reutilizável contém regras de um caso de uso particular. Fonte: `13-9-better-together-or-better-apart.md`, pp. 82, 85.
- [ ] **Abstração difícil de descrever:** explicar completamente a unidade exige uma descrição longa, vaga ou cheia de detalhes internos. Fonte: `19-15-write-the-comments-first.md`, pp. 147–148.
- [ ] **Camadas com a mesma abstração:** uma camada apenas replica a interface da outra sem retirar complexidade de nenhum lado. Fonte: `11-7-different-layer-different-abstraction.md`, pp. 65–71.

### Acoplamento e decomposição

- [ ] **Método de repasse:** uma operação só encaminha argumentos a outra com assinatura semelhante e não acrescenta responsabilidade. Fonte: `11-7-different-layer-different-abstraction.md`, pp. 66–70; `13-9-better-together-or-better-apart.md`, pp. 86–87.
- [ ] **Repetição substancial:** uma regra ou trecho não trivial precisa ser atualizado em vários lugares. Fonte: `09-5-information-hiding-and-leakage.md`, pp. 45–47; `13-9-better-together-or-better-apart.md`, p. 82.
- [ ] **Métodos conjugados:** entender ou usar uma unidade requer acompanhar a implementação de outra unidade relacionada, sem uma fronteira independente útil. Fonte: `13-9-better-together-or-better-apart.md`, pp. 88–90.
- [ ] **Divisão por tamanho:** funções, métodos ou arquivos foram quebrados apenas por comprimento, gerando passagens de estado e chamadas coordenadas. Fonte: `13-9-better-together-or-better-apart.md`, pp. 87–90.
- [ ] **Parâmetro repassado sem uso intermediário:** vários níveis carregam um valor que só é consumido adiante. Fonte: `11-7-different-layer-different-abstraction.md`, pp. 71–74.
- [ ] **Configuração sem motivo concreto:** uma opção torna o uso comum mais difícil, embora a maioria dos consumidores não precise controlá-la. Fonte: `12-8-pull-complexity-downwards.md`, pp. 76–77.

### Erros, nomes e clareza

- [ ] **Caso excepcional artificial:** uma condição de erro existe mesmo quando a operação poderia ter uma semântica natural e correta para aquele estado. Fonte: `14-10-define-errors-out-of-existence.md`, pp. 94–97.
- [ ] **Falha escondida:** erro é capturado e descartado, ou o fluxo informa sucesso sem ter concluído a operação. Fonte: `14-10-define-errors-out-of-existence.md`, pp. 98–105.
- [ ] **Comentário repete código:** o comentário só narra uma ação que já está explícita ao lado. Fonte: `17-13-comments-should-describe-things-that-aren-t-obvious-from-the-code.md`, pp. 116–120.
- [ ] **Comentário de interface expõe implementação:** documentação do contrato obriga o leitor a entender detalhes internos desnecessários ao uso. Fonte: `17-13-comments-should-describe-things-that-aren-t-obvious-from-the-code.md`, pp. 127–131.
- [ ] **Nome vago ou ambíguo:** o nome não permite inferir o conceito ou pode ser confundido com outro. Fonte: `18-14-choosing-names.md`, pp. 136–144.
- [ ] **Comportamento não óbvio:** leitores não conseguem prever o efeito de uma operação sem investigação longa; falta simplificar o desenho ou explicar o detalhe necessário. Fonte: `22-18-code-should-be-obvious.md`, pp. 160–165.

## Erros comuns de IA fornecidos pelo usuário

Esta seção é conteúdo adicional do usuário, separado dos princípios atribuídos ao livro.

- [ ] Criar abstrações, camadas ou opções que ninguém pediu.
- [ ] Criar funções ou classes que só repassam chamadas.
- [ ] Fragmentar o código em pedaços que só se entendem juntos.
- [ ] Repetir a mesma regra ou decisão em vários arquivos.
- [ ] Capturar exceções sem necessidade ou esconder erros.
- [ ] Comentar o óbvio e deixar de explicar o porquê.
- [ ] Usar nomes vagos como `data`, `manager`, `helper` ou `utils`.
- [ ] Remendar o código sem ajustar o design quando a mudança pede.
- [ ] Ignorar padrões que o projeto já usa.
