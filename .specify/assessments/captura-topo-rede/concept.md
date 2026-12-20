# Concept: captura topo na rede (107)

## Opções

- **A (recomendada)**: teste de rede com roteiro: 7 waypoints (≤ 0,9 m) até A, B, C e 3 `sinalizar_alavanca` espaçados; assertar `ilhas_capturadas()` contém a ilha 1. Sem mudança de produção.
- **B**: teste unitário no `sim` direto (sem rede); já coberto pelos testes de simulação e não prova a fronteira autoritativa.
- **C**: não fazer; a captura legítima fica sem prova na rede.

## Recomendação

A: reusa 106 e 104; menor custo; prova o critério central.
