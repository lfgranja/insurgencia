# Decision: toda a entrada na rede (122)

- **Slug**: entrada-total
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Habilidades conectadas não chegam ao servidor. |
| Evidence strength | strong | Fila local e substituição do espelho lidas no código. |
| Value vs. inaction | strong | Completa a fase 3 com uma mudança. |
| Feasibility / appetite fit | strong | 1 função + 1 sistema. |
| Strategic fit | strong | Plano da fatia jogável. |
| Risk posture | adequate | Ordem de sistemas é [INF]; o gate cobre a compilação e o teste a função. |

## Handoff

- Problema: entrada das habilidades descartada no modo conectado.
- Conceito: A.
- Dentro: `crates/cliente`. Fora: reproduzir as habilidades visualmente.
- Sucesso: função de drenagem testada + sistema compilado; visual [NV].
