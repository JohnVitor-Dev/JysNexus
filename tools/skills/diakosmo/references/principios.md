# Princípios consolidados e fontes

Estas regras foram consolidadas das notas validadas dos capítulos. As fontes indicam arquivo de capítulo, páginas e seções disponíveis na extração. Os exemplos da aplicação devem ser escritos em pseudocódigo ou na linguagem do projeto; o livro contém exemplos específicos que não definem uma linguagem obrigatória.

## Complexidade e melhoria contínua

- Avalie complexidade pelo esforço para entender e mudar; priorize áreas que mudam com frequência. `06-2-the-nature-of-complexity.md`, pp. 19–26, §§ 2.1–2.4.
- Observe dependências, obscuridade e amplificação de mudanças; torne dependências restantes explícitas e evite acumular pequenas complicações. `06-2-the-nature-of-complexity.md`, pp. 21–26, §§ 2.2–2.4.
- Compare alternativas antes de fixar a estrutura; use as desvantagens encontradas para elaborar opções melhores. `15-11-design-it-twice.md`, pp. 106–108.
- Prefira a estrutura mais simples que resolva o problema e considere o custo futuro de manutenção. `26-22-conclusion.md`, pp. 188–189.

## Interfaces, módulos e camadas

- Encapsule decisões mutáveis e organize unidades pelo conhecimento que possuem, não apenas pela ordem temporal das etapas. `09-5-information-hiding-and-leakage.md`, pp. 44–53, §§ 5.1–5.9.
- Evite expor representações internas. Forneça padrões sensatos para o caso comum, mantendo configurável o que os consumidores realmente precisam controlar. `09-5-information-hiding-and-leakage.md`, pp. 50–53, §§ 5.6–5.9.
- Prefira operações de domínio gerais a métodos ligados a ações particulares de interface; separe especializações do mecanismo central. `10-6-general-purpose-modules-are-deeper.md`, pp. 54–64, §§ 6.1–6.8.
- Dê a cada camada uma abstração útil. Remova repasses rasos e avalie wrappers, decorators, objetos de contexto e argumentos em cadeia pelos custos e benefícios concretos. `11-7-different-layer-different-abstraction.md`, pp. 65–74.
- Puxe complexidade relacionada para o módulo quando isso simplifica o uso, sem transformar um módulo em concentrador de toda a complexidade. Justifique parâmetros de configuração. `12-8-pull-complexity-downwards.md`, pp. 75–78, §§ 8.1–8.3.
- Reúna partes que compartilham conhecimento ou cuja combinação simplifica o uso; separe conceitos quando a combinação deixa a interface ou representação mais difícil. `13-9-better-together-or-better-apart.md`, pp. 80–90, §§ 9.1–9.9.
- Remova repetição quando a extração tiver interface simples. Divida funções ou métodos por melhoria de abstração e compreensão independente, não por comprimento. `13-9-better-together-or-better-apart.md`, pp. 82, 86–90.

## Erros e resiliência

- Reconsidere a semântica para eliminar estados de erro artificiais. Quando a condição não puder ser eliminada, concentre o tratamento onde a recuperação for apropriada, agregue falhas compatíveis e não esconda informação necessária aos chamadores. `14-10-define-errors-out-of-existence.md`, pp. 94–105, §§ 10.2–10.10.
- Para falhas raras sem recuperação útil, escolha uma resposta simples somente conforme os requisitos de resiliência do sistema. `14-10-define-errors-out-of-existence.md`, pp. 102–104, § 10.8.

## Comentários, nomes e legibilidade

- Documente contratos abstratos, decisões de design e informação que não cabe no código; mantenha a documentação perto do que descreve e evite duplicá-la. `16-12-why-write-comments-the-four-excuses.md`, pp. 110–115, §§ 12.1–12.6.
- Comente o que não é óbvio, incluindo o significado de variáveis, restrições e motivos relevantes. Separe contrato de interface dos detalhes de implementação. `17-13-comments-should-describe-things-that-aren-t-obvious-from-the-code.md`, pp. 116–134, §§ 13.1–13.8.
- Escolha nomes precisos e intuitivos. Ajuste seu comprimento ao contexto e à distância dos usos; dificuldade persistente de nomeação é um indício para reexaminar o design. `18-14-choosing-names.md`, pp. 136–144.
- Escreva comentários de interface durante o desenho e use uma descrição clara da abstração para avaliar se a interface é completa, concisa e compreensível. `19-15-write-the-comments-first.md`, pp. 145–149, §§ 15.1–15.5.
- Siga convenções existentes; só substitua uma convenção com justificativa e migração coerente. Não imponha uniformidade entre coisas diferentes. `21-17-consistency.md`, pp. 156–159, §§ 17.1–17.3.
- Torne o comportamento óbvio com estrutura, nomes e formatação; documente desvios de expectativas e use comentários para a informação que o código não revela. `22-18-code-should-be-obvious.md`, pp. 160–165, §§ 18.1–18.3.

## Paradigmas, testes e desempenho

- Avalie herança, composição, padrões e paradigmas pelo efeito sobre dependências e complexidade no problema concreto. `23-19-software-trends.md`, pp. 166–172, §§ 19.1–19.7.
- Testes podem tornar mudanças estruturais mais seguras, mas fatias de teste por funcionalidade não devem ditar por si só o design. `23-19-software-trends.md`, pp. 169–171, §§ 19.3–19.4.
- Busque eficiência natural; meça antes de otimizar, procure primeiro mudanças fundamentais e preserve a simplicidade no caminho crítico. `24-20-designing-for-performance.md`, pp. 173–183, §§ 20.1–20.5.
