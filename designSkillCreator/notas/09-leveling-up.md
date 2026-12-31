# Notas — 09-leveling-up.md

> Fonte: refactoring-ui-md/capitulos/09-leveling-up.md

## Regras

### Regra 1 — Estudar decisões que você não teria tomado
- **Regra:** Ao analisar um design de que gosta, identifique escolhas não intuitivas que você nunca teria feito e pergunte por que funcionam, para incorporá-las ao seu repertório.
- **Quando usar:** Ao revisar referências, concorrentes ou telas admiradas para ampliar o repertório e encontrar soluções menos óbvias (ex.: inverter a cor de fundo de um seletor de data, posicionar um botão dentro de um campo de texto, usar duas cores de fonte num título).
- **Quando não usar:** Como justificativa para copiar aparência sem entender o contexto; a regra é extrair a ideia/intenção, não reproduzir o visual de outra marca.
- **Exemplo certo:** Diante de um app admirado, anotar "o botão fica dentro do input em vez de ao lado" e avaliar se essa decisão resolve um problema real no seu projeto.
- **Exemplo errado:** Apenas admirar a tela como um todo e não registrar nenhuma decisão concreta que possa ser reaplicada.
- **Fonte:** refactoring-ui-md/capitulos/09-leveling-up.md, páginas 250–251, seção "Look for decisions you wouldn't have made".

### Regra 2 — Reconstruir interfaces favoritas sem inspecionar o código
- **Regra:** Recrie de memória, e sem abrir as ferramentas de desenvolvedor, um design que admira; as diferenças entre sua versão e a original revelam os detalhes de acabamento.
- **Quando usar:** Em estudo deliberado de UI, para descobrir ajustes finos que não são óbvios só de olhar (ex.: reduzir entrelinha de títulos, adicionar espaçamento entre letras em texto maiúsculo, combinar múltiplas sombras).
- **Quando não usar:** Como atalho para reproduzir o produto de terceiros em trabalho comercial ou para copiar estilos prontos via inspeção; e não substitui testes com usuários nem requisitos do projeto.
- **Exemplo certo:** Recriar uma tela do zero pela observação e então comparar com a original para entender por que a sua parece menos polida.
- **Exemplo errado:** Abrir o devtools e copiar os valores de CSS diretamente, perdendo a oportunidade de perceber o motivo de cada escolha.
- **Fonte:** refactoring-ui-md/capitulos/09-leveling-up.md, páginas 251–252, seção "Rebuild your favorite interfaces".

### Regra 3 — Registrar truques concretos de acabamento encontrados
- **Regra:** Transforme cada descoberta da comparação num truque nomeado e reaplicável, como "reduzir line-height em títulos", "adicionar letter-spacing a texto maiúsculo" ou "combinar múltiplas sombras".
- **Quando usar:** Ao perceber uma diferença de acabamento entre sua reprodução e a referência, ou ao documentar aprendizados para uso futuro em projetos reais.
- **Quando não usar:** Quando o truque não se aplicar ao contexto tipográfico/visual do projeto; não aplicar cegamente só porque ficou bonito na referência.
- **Exemplo certo:** Anotar "títulos com line-height menor que o corpo" e testar no seu design system.
- **Exemplo errado:** Guardar apenas a impressão genérica "a referência é mais bonita" sem traduzir em uma ação de CSS/design.
- **Fonte:** refactoring-ui-md/capitulos/09-leveling-up.md, página 252, trecho dos truques descobertos ao reconstruir.

### Nota sobre o capítulo
O capítulo é uma conclusão sobre prática contínua de estudo; não traz regras de layout, cor ou componente específicos. As regras acima são as orientações aplicáveis; o restante (incluindo as figuras ilustrativas) são exemplos visuais de apoio, não regras adicionais. As imagens do capítulo não foram consultadas por serem apenas ilustrações de apoio.
