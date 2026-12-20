# Decision: captura topo na rede (107)

- **Slug**: captura-topo-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | É o critério central de captura do §16.4 e não tem prova na rede. |
| Evidence strength | strong | Regras de alavanca, alcances e observabilidade lidos no código. |
| Value vs. inaction | strong | Fecha a captura legítima e destrava o caminho da vitória. |
| Feasibility / appetite fit | strong | Só teste; reusa roteiro (106) e mundo semeado (104). |
| Strategic fit | strong | Avanço direto do aceite do MVP. |
| Risk posture | strong | Loopback, sem exposição; rollback trivial. |

## Handoff

- Problema: falta prova de captura legítima da Ilha Topo pela rede.
- Conceito: opção A (teste com roteiro de 3 alavancas).
- Dentro: `crates/servidor/tests/rede.rs`. Fora: os demais critérios.
- Sucesso: `ilhas_capturadas()` contém a ilha 1 e os clientes convergem.
