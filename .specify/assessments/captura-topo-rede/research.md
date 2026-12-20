# Research: captura topo na rede (107)

**Pergunta decisória**: que evidência separa `go` de `kill`? Uma partida de rede em que o cliente percorre as três alavancas em ordem e o servidor marca a ilha como capturada.

## Achados

- `aplicar_sinalizar_alavanca`: escolhe a alavanca mais próxima (≤ 2,0 m); se for a esperada, `progresso += 1`; se `progresso >= ordem.len()`, `capturada = true`; fora de ordem, `progresso = 0` e bloqueio de 60 ticks. `[EV]` (sim no head).
- Posições: `[(-1.5,-2.36), (0.0,-1.5), (1.5,-2.36)]`. A nota do sim afirma separação suficiente para a alavanca mais próxima ser inequívoca, mas L1–L2 = 1,729 m < `ALCANCE_ALAVANCA_M` 2,0 m; a inequivocidade vale pelos pontos escolhidos no teste (0,36 m da alvo; 1,58 m da não-alvo mais próxima). `[EV]` (constantes), `[INF]` (pontos).
- O roteiro do cliente de teste (106) envia passos por tick e `ServidorRede::ilhas_capturadas()` observa o resultado. `[EV]`.
- Pontos de parada propostos: A=(-1.5,-2.0) → L1; B=(0.0,-1.0) → L2; C=(1.5,-2.0) → L3; distâncias ≤ 1,58 m da alavanca alvo e maiores às demais. `[INF]` calculado das constantes - o teste prova.

## Síntese

Fechável só com teste no crate `servidor` (nenhuma mudança de produção, além do que já existe). Cobertura: código no head; sem números de desempenho.
