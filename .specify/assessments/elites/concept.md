# Concept: elites semeadas (130)

## Opções

- **A - API `adicionar_pnj_elite` + composição 1 entre os 4 guardas de boot do espelho** (recomendada): mínima, determinística, consumida pelo cliente jogável; stats inalterados (a mecânica de elite hoje é a duração de rumores).
- **B - Composição por ilha com stats multiplicados**: exige orçamento de poder e nova regra de dano/PV; sem fonte canônica.
- **C - Só testar a mecânica existente (sem seed)**: não fecha o item "semeadas de fábrica".

## Recomendação

A: `elite_inicial(id)` na lib do cliente (exatamente 1 id, testado), `adicionar_pnj_elite` no `sim` e a composição documentada como `[HIPÓTESE]`.
