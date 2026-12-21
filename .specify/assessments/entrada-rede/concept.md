# Concept: entrada do jogador na rede (121)

## Opções

- **A (recomendada)**: `EspectadorCompartilhado::novo_com_fila` + recurso `FilaJogador` no cliente; `mover_jogador` enfileira `mover` (passo de 0,5 m, 1 a cada 10 ticks do espelho) no modo conectado e não muta o local.
- **B**: mapear TODAS as teclas de habilidade para a fila de uma vez; grande e sem prova visual.
- **C**: não fazer.

## Recomendação

A: movimento primeiro (a entrada mais usada), com throttle; as habilidades seguem o mesmo padrão depois.
