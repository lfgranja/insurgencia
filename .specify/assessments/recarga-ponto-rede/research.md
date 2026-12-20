# Research: recarga do ponto na rede (110)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste em que Materiais ≥ 20 no fim só é possível com 4 ciclos, ou seja, 3 do estoque inicial + recarga + 1.

## Achados

- Estoque 3 ciclos × 5 = 15 máximo antes da recarga; 20 exige recarga. `[EV]` (constantes).
- Recarga de 600 ticks (20 s) após esgotar; coleta recusada enquanto `recarga_ticks > 0` ou `ciclos_restantes == 0`. `[EV]`.
- O roteiro (106) permite um segundo `coletar_ponto` depois da recarga. `[EV]`.
- Nenhum accessor novo é necessário: os Materiais finais são a prova. `[INF]` - o teste confirma.

## Síntese

Test-only, viável com 1 teste de ~1200 ticks. Cobertura: código no head.
