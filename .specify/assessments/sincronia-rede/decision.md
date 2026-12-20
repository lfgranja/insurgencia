# Decision: sincronia na rede (108)

- **Slug**: sincronia-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Critério do §16.4 sem prova na rede. |
| Evidence strength | strong | Regra de contagem e constante lidas no código. |
| Value vs. inaction | adequate | Fecha mais 1 critério cooperativo. |
| Feasibility / appetite fit | strong | 1 accessor + 2 testes; sem mudança no sim. |
| Strategic fit | strong | Aceite do MVP. |
| Risk posture | strong | Loopback; rollback trivial. |

## Handoff

- Problema: sem prova de sincronia por peers distintos na rede.
- Conceito: opção A.
- Dentro: `crates/servidor`. Fora: placas posicionais (não modeladas), demais critérios.
- Sucesso: 3 peers → 1; 1 peer repetindo → 0; convergência.
