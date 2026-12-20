# Concept: gás escalonado na rede (109)

## Opções

- **A (recomendada)**: `ServidorRede::vida(peer)` + teste de 320 ticks: 2 peers sinalizam (janela expira), 1 terceiro sinal dispara o gás; assertar vida < `VIDA_MAXIMA` nos três e convergência.
- **B**: expor o estado de gás em vez da vida; mais superfície, mesma prova.
- **C**: não fazer; critério sem prova.

## Recomendação

A.
