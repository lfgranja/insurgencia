# Intake: fila de comandos na rede (120)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 3)**: as teclas do jogador viram `Comando` na rede.
- **Operador**: seguir a fatia jogável.
- **Captura (código atual)**: o cliente de rede envia só o que o próprio loop decide (mover/rota/forja); não há entrada externa. A entrada do cliente Bevy roda em outro contexto e precisa entregar comandos à thread de rede (que não é `Send` para o App).

## Restate neutro

Falta um canal seguro para a entrada do jogador entregar comandos ao cliente de rede em execução, e falta provar que o servidor os aplica.

## NEEDS CLARIFICATION

Nenhuma.
