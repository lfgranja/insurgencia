# Research: entrada do jogador na rede (121)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um cliente conectado cuja fila de comandos recebe o movimento do teclado, com a rede aplicando-o no servidor.

## Achados

- `EspectadorCompartilhado` constrói `ClienteRede::novo_espectador` (sem fila); estender com `novo_com_fila` é uma variante do mesmo laço. `[EV]`.
- `mover_jogador` calcula o deslocamento e muta o mundo local; no modo conectado o mundo é substituído a cada frame, então a mutação é inócua. Um ramo que enfileira substitui a mutação. `[EV]`.
- Limite de movimento por comando: 1,0 m; passos de 0,5 m são sempre válidos. `[EV]`.
- Throttle por tick do espelho (1 comando a cada 10 ticks) evita inundar a rede. `[INF]` - o teste do servidor cobre a aplicação.

## Síntese

Viável: variante com fila no espectador + ramo no movimento + testes no crate `rede`. O resultado visual continua [NV].
