# Decision: aceite de captura forjada (103)

- **Slug**: aceite-captura-forjada
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | O §16.4 pede a recusa de captura forjada; hoje só há prova para ação inexistente. |
| Evidence strength | strong | Código do `sim`/`servidor` lido no head; recusa e estruturas existem. |
| Value vs. inaction | adequate | Fecha 1 dos 18 critérios com prova executável; não muda o jogo. |
| Feasibility / appetite fit | strong | Mudança pequena no crate `servidor` + teste; sem dependência nova. |
| Strategic fit | strong | Avanço direto do aceite do MVP (§16.4) na stack vigente. |
| Risk posture | strong | Loopback, sem exposição; rollback trivial. |

## Handoff

- Problema: falta prova de recusa de captura forjada e neutralidade da ilha.
- Conceito: opção A (forja parametrizável + accessor + teste de integração).
- Dentro: `crates/servidor` e artefatos SDD. Fora: os demais 17 critérios; rede pública.
- Sucesso: recusa `AlavancaForaDeAlcance`, zero replicação, nenhuma ilha capturada, convergência.
