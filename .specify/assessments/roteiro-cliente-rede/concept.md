# Concept: roteiro no cliente de teste (106)

## Opções

- **A (recomendada)**: `PassoRoteiro { tick, acao, destino }` e `ClienteRede::novo_com_roteiro`; o roteiro substitui o mover padrão e envia cada passo quando o espelho alcança o tick. Teste: 6 waypoints até o ponto, `coletar_ponto`, 210 ticks, assertar Materiais ≥ 5 no coletor e 0 no outro.
- **B**: teste em processo com `Mundo` direto (sem rede); não prova a fronteira autoritativa.
- **C**: não fazer; a coleta legítima fica sem prova na rede.

## Recomendação

A: reusa o caminho autoritativo e destrava os próximos critérios.
