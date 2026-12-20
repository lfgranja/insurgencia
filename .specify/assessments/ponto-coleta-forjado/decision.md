# Decision: ponto de coleta forjado (105)

- **Slug**: ponto-coleta-forjado
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | O critério é literal do §16.4 e não tem prova na rede. |
| Evidence strength | strong | Validação de alcance e Materiais iniciais lidos no código. |
| Value vs. inaction | adequate | Fecha mais 1 critério com prova; não muda regras. |
| Feasibility / appetite fit | strong | 1 accessor + 1 teste; padrão já estabelecido pela 104. |
| Strategic fit | strong | Avanço direto do aceite do MVP. |
| Risk posture | strong | Loopback, sem exposição; rollback trivial. |

## Handoff

- Problema: falta prova de recusa e de não crédito na coleta forjada.
- Conceito: opção A (accessor de Materiais + teste de 120 ticks).
- Dentro: `crates/servidor`. Fora: os demais critérios; rede pública.
- Sucesso: recusa `DestinoInvalido`, Materiais 0, convergência.
