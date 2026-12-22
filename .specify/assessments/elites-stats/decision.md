# Decision: stats de elite (133)

- **Slug**: elites-stats
- **Decided**: 2026-12-22
- **Veredito**: go
- **Go scope**: unconditional (stats são `[HIPÓTESE]` de protótipo permitida; composição já autorizada)

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Elite sem stats não se distingue de guarda comum. |
| Evidence strength | strong | Código (PV/dano únicos) + pesquisa do ciclo 130. |
| Value vs. inaction | strong | Torna a elite perceptível e testável. |
| Feasibility / appetite fit | strong | Duas constantes e dois usos. |
| Strategic fit | strong | Estende a frente de elites autorizada. |
| Risk posture | medium | Balanceamento é hipótese; números pequenos e documentados. |

## Handoff

- Problema: elite sem stats.
- Conceito: opção A.
- Dentro: `PV_PNJ_ELITE`, `MULTIPLICADOR_DANO_ELITE`, usos no seed/ataque, teste.
- Fora: tabela de níveis, campos novos no `Pnj`.
- Sucesso: teste compara PV e dano entre comum e elite.
- Unknowns: balanceamento real (hipótese a recalibrar com métricas).
