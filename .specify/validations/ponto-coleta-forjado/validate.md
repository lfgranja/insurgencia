# Validate (R4) — ponto-coleta-forjado (105)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-105-001 | `materiais(peer)` | [EV] usado no teste |
| FR-105-002 | recusa `DestinoInvalido` | [EV] asserção de `recusas` |
| FR-105-003 | zero crédito em 120 ticks | [EV] `materiais == 0` |
| FR-105-004 | convergência | [EV] `convergiu()` |
| FR-105-005 | sem protocolo | [EV] diff só em `rede.rs`/testes/docs |
| SC-105-005 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`). Sem mudança canônica no GDD.
