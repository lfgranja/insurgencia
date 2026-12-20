# Decision: gás escalonado na rede (109)

- **Slug**: gas-escalonado-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Critério do §16.4 sem prova na rede. |
| Evidence strength | strong | Mecânica de janela/memória/gás lida no código. |
| Value vs. inaction | adequate | Fecha a penalidade da entrada pingada. |
| Feasibility / appetite fit | strong | 1 accessor + 1 teste; sem mudança no sim. |
| Strategic fit | strong | Aceite do MVP. |
| Risk posture | adequate | Timing da janela é o risco; o teste falha alto, nunca em silêncio. |

## Handoff

- Problema: sem prova de gás na entrada fora da janela.
- Conceito: opção A.
- Dentro: `crates/servidor`. Fora: os demais critérios.
- Sucesso: vida < máxima nos 3, convergência, 0 captura.
