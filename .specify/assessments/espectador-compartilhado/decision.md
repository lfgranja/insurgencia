# Decision: espectador compartilhado (118)

- **Slug**: espectador-compartilhado
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | O render precisa do espelho sem bloquear. |
| Evidence strength | strong | Restrição `!Send`, campos `Clone` e erro de bind verificados no código. |
| Value vs. inaction | adequate | Peça reusável da fase 2. |
| Feasibility / appetite fit | strong | 1 struct + 1 derive + 1 teste. |
| Strategic fit | strong | Caminho da fatia jogável. |
| Risk posture | adequate | Clone por frame é limitação registrada. |

## Handoff

- Problema: espelho inacessível sem bloquear.
- Conceito: A.
- Dentro: `crates/rede`, derive `Clone` em `Mundo`. Fora: plugin Bevy.
- Sucesso: espelho lido com tick correto após a partida.
