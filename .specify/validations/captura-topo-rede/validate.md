# Validate (R4) — captura-topo-rede (107)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-107-001 | rota e 3 sinais no alcance | [EV] teste novo |
| FR-107-002 | `ilhas_capturadas()` contém 1 | [EV] asserção |
| FR-107-003 | `progresso_alavancas()` contém (1,3) | [EV] asserção |
| FR-107-004 | convergência; sem código de produção | [EV] `convergiu()`; diff só no teste/docs |
| FR-107-005 | janelas 240/1350 | [EV] sinais espaçados 35 ticks |
| SC-107-004 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`). Sem mudança canônica no GDD.
