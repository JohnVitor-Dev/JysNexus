---
name: diakosmo
description: Ajuda a escrever, revisar, refatorar e planejar código e estrutura de projetos com foco em reduzir complexidade. Use em qualquer linguagem e paradigma; aplique as convenções do repositório atual.
---

# Diakosmo — Design de código com baixa complexidade

Use esta skill para implementar mudanças, revisar código, refatorar e planejar a organização de módulos, componentes, funções, serviços e arquivos. O objetivo é reduzir o custo de entender e mudar o sistema, preservando o comportamento e atendendo ao pedido.

## Regras de contexto

- Os princípios são independentes de linguagem e paradigma. Não presuma orientação a objetos; trate “módulo” como qualquer unidade com responsabilidade e interface reconhecíveis.
- Antes de sugerir um desenho, siga os padrões, ferramentas, nomes e estrutura que o projeto já usa. Convenções do projeto e da linguagem têm prioridade sobre exemplos desta skill.
- Use pseudocódigo nos exemplos desta skill. Ao trabalhar no projeto, escreva na linguagem existente.
- Não crie camadas, abstrações, configurações, extensões ou generalizações sem uma necessidade concreta no pedido ou no código existente.
- Corretude, segurança e invariantes de dados têm prioridade sobre elegância de design. Antes de simplificar ou reorganizar abstrações, verifique bugs reais, casos de borda (limites numéricos, valores zero/negativos/nulos, divisão por zero, faixas inválidas), falhas silenciosas e efeitos colaterais perigosos — propondo sempre a menor correção segura, sem inventar camadas extras.
- Trate cada red flag como um sinal interno para investigar alternativas, não como prova automática de defeito nem como formulário obrigatório. Compare o custo total para chamadores, implementação, manutenção e casos de uso.

## Fluxo de trabalho

1. **Entenda o contexto existente.** Leia somente os arquivos necessários para localizar o comportamento pedido, suas fronteiras e os padrões próximos. Identifique convenções relevantes e mantenha-as.
2. **Defina o resultado esperado.** Registre o comportamento que precisa existir, os casos comuns, os casos de borda e as restrições dadas. Não amplie o escopo.
3. **Localize o custo de complexidade.** Procure dependências, decisões repetidas, conhecimento vazando entre unidades, casos especiais recorrentes, interfaces difíceis e pontos que exigem entender vários trechos juntos. Priorize problemas que mudam com frequência ou afetam muitos usos.
4. **Compare desenhos antes de fixar um.** Considere ao menos a estrutura atual e uma alternativa plausível. Para cada uma, avalie simplicidade de uso, dependências, informação escondida, custo de mudança e casos que ficam mais difíceis. Escolha a alternativa mais simples que atende aos requisitos reais.
5. **Defina responsabilidades e fronteiras.** Agrupe o que compartilha conhecimento; separe conceitos que evoluem ou são usados independentemente. Dê a cada unidade uma interface útil e uma abstração coerente. Não decomponha só por tamanho ou ordem temporal.
6. **Faça a mudança completa.** Se o pedido exigir alteração de design, corrija a causa estrutural junto da implementação. Elimine duplicação e tratamento especial quando uma semântica simples e correta puder absorvê-los. Preserve erros que chamadores precisam conhecer.
7. **Revise pelo uso e pela corretude.** Confirme invariantes, casos de borda e tratamento de erros reais; depois verifique se a tarefa comum fica direta, se os chamadores não precisam conhecer detalhes internos, se cada camada acrescenta uma responsabilidade real e se a mudança segue as convenções existentes. Use [red-flags.md](references/red-flags.md) como referência interna de diagnóstico.
8. **Comunique o resultado.** Resuma o que mudou, a razão de design, os arquivos ou fronteiras afetados e limitações relevantes. Para planejamento sem implementação, apresente a estrutura proposta, responsabilidades, dependências e decisões ainda em aberto.

## Como planejar estrutura

- Comece pelos conceitos e conhecimentos que mudam, não por uma lista abstrata de camadas.
- Para cada unidade proposta, descreva em uma frase o que ela sabe ou garante, o que expõe e quem depende dela.
- Mantenha juntas as partes que compartilham uma decisão mutável. Separe responsabilidades quando isso reduzir dependências ou permitir compreensão e mudança independentes.
- Prefira poucas unidades com interfaces úteis a muitas unidades rasas. Uma unidade pequena só merece fronteira própria quando essa fronteira reduz complexidade para alguém.
- Deixe o caso comum simples. Coloque opções raras em um caminho secundário quando isso for seguro e adequado aos requisitos.
- Não imponha uma estrutura universal. Adapte o plano ao tamanho, domínio e convenções observados no projeto.

## Formato sugerido de revisão

1. **Achados**, ordenados por risco real (corretude/segurança primeiro, depois impacto de manutenção e frequência de mudança), com arquivo/localização e consequência concreta.
2. **Mudança recomendada**, descrevendo a menor alteração segura que corrige o risco e a causa estrutural.
3. **Alternativas e custos**, quando houver uma decisão real entre desenhos.

Use [red-flags.md](references/red-flags.md) como lente interna durante a análise e mencione apenas os sinais realmente presentes que causem efeito observável (não imprima a checklist completa nem liste itens ausentes). Se não houver problema relevante, diga isso diretamente.

## Princípios de referência

Consulte [principios.md](references/principios.md) para as regras consolidadas do livro e suas fontes por capítulo, página e seção. A checklist separa os sinais derivados do livro das regras adicionais fornecidas pelo usuário.
