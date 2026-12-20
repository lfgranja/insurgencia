# Decision: recarga do ponto na rede (110)

- **Slug**: recarga-ponto-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Parte do critério do §16.4 sem prova na rede. |
| Evidence strength | strong | Constantes e recusa lidas no código. |
| Value vs. inaction | adequate | Fecha o critério da Ilha Inferior na rede. |
| Feasibility / appetite fit | strong | Test-only; 520 ticks. |
| Strategic fit | strong | Aceite do MVP. |
| Risk posture | adequate | Timing longo é o risco; falha alta, nunca silenciosa. |

## Handoff

- Problema: sem prova de esgotamento e recarga na rede.
- Conceito: A (teste de esgotamento e recusa).
- Dentro: `crates/servidor/tests/rede.rs`. Fora: os demais critérios.
- Sucesso: Materiais ≥ 20 no fim e convergência.
