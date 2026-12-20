# Concept: ponto de coleta forjado (105)

## Opções

- **A (recomendada)**: accessor `ServidorRede::materiais(peer)` + teste com 120 ticks forjando `coletar_ponto` no destino do ponto a partir do spawn; asserções: recusa exata, Materiais zero, convergência.
- **B**: expor o estado do ponto (ciclos/coletor) em vez dos Materiais; mais superfície e menos direto ao critério.
- **C**: não fazer; o critério fica sem prova na rede.

## Recomendação

A: mínimo, mede exatamente "sem crédito", e 120 ticks removem a vacuidade temporal.
