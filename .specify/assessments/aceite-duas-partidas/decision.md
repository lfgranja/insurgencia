# Decision: aceite em duas partidas (124)

- **Slug**: aceite-duas-partidas
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | É o critério de fechamento do MVP. |
| Evidence strength | strong | Vitória, forja e custo verificados. |
| Value vs. inaction | strong | Torna o aceite executável. |
| Feasibility / appetite fit | strong | Helper + teste ignorado. |
| Strategic fit | strong | Caminho principal do item 1. |
| Risk posture | strong | Fora do gate padrão; falha alta. |

## Handoff

- Problema: aceite formal não executável.
- Conceito: A.
- Dentro: `crates/servidor/tests/rede.rs`. Fora: rodar em CI por padrão.
- Sucesso: duas partidas com vitória, a segunda com cliente modificado, e teste ignorado no gate padrão.
