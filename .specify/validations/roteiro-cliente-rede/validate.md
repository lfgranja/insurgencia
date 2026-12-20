# Validate (R4) — roteiro-cliente-rede (106)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-106-001 | `novo_com_roteiro` | [EV] teste novo |
| FR-106-002 | mover padrão desativado; passo único | [EV] código + teste |
| FR-106-003 | rota até o ponto e coleta | [EV] `coleta_legitima...` |
| FR-106-004 | Materiais ≥ 5 / 0 | [EV] asserções |
| FR-106-005 | convergência, sem protocolo | [EV] `convergiu()`; diff só `rede.rs`/testes/docs |
| SC-106-004 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`). Sem mudança canônica no GDD.
