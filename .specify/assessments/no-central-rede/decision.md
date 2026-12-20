# Decision: conversão de Nó na rede (113)

- **Slug**: no-central-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional
- **Revisita**: o `defer` de `propaganda-no-rede` (111) no gatilho "resolver primeiro o lag do espelho", cumprido no ciclo 112.

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | A vitória nunca foi provada na rede. |
| Evidence strength | strong | Nível, canal e accessores lidos no código; limite já provado no 112. |
| Value vs. inaction | strong | Primeira prova da Ilha Central na rede. |
| Feasibility / appetite fit | adequate | ~2500 ticks; custo de CI cresce. |
| Strategic fit | strong | Aceite do MVP. |
| Risk posture | adequate | Se falhar, o motivo aparece alto no teste; não se declara verde falso. |

## Handoff

- Problema: Ilha Central sem prova na rede.
- Conceito: A.
- Dentro: `crates/servidor`. Fora: protocolo v3; vitória completa.
- Sucesso: Resistência 70, Nó 1 convertido, convergência.
