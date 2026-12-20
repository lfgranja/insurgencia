# Research: roteiro no cliente de teste (106)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um cliente com roteiro que, por UDP real, chega ao ponto de coleta e coleta legitimamente, com Materiais creditados e convergência.

## Achados

- `mover` valida o destino a até `LIMITE_MOVIMENTO_M = 1.0` da posição atual; dá para cobrir 5,66 m com ~6 waypoints de 0,99 m. `[EV]` (sim no head).
- O espelho aplica comandos replicados e avança o tick; o roteiro pode ser indexado pelo tick do espelho (determinístico) e enviado um passo por vez. `[EV]` (rede.rs).
- Crédito de Materiais: 5 por ciclo de 3 s enquanto o jogador permanece no ponto (`coleta_ponto`), observável por `ServidorRede::materiais` (spec 105). `[EV]`.
- Espaçamento de 10 ticks entre waypoints garante que o comando anterior já foi aplicado no servidor (lag de rede de poucos ticks em loopback). `[INF]` declarada - o teste prova.

## Síntese

Viável com mudança pequena no `ClienteRede` (roteiro opcional) e um teste de 210 ticks. Cobertura: código no head; sem números de desempenho.
