# Intake: entrada do jogador na rede (121)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 3)**: as teclas do jogador viram `Comando` na rede.
- **Operador**: seguir a fatia jogável.
- **Captura (código atual)**: `FilaComandos` existe no crate `rede` (120); o cliente conectado usa `EspectadorCompartilhado` (somente-recepção, 118) e `mover_jogador` muta o mundo local, que é substituído pelo espelho a cada frame.

## Restate neutro

No modo conectado, o movimento do jogador não chega ao servidor: o cliente lê o espelho mas não envia nada; falta a ponte teclado -> fila -> rede.

## NEEDS CLARIFICATION

Nenhuma.
