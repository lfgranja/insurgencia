# Validate (R4) — dois-jogadores (123)

**Status**: aprovado · **Data**: 2026-12-21

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-123-001 | dois clientes com rotas | [EV] teste |
| FR-123-002 | posições finais exatas | [EV] asserções |
| FR-123-003 | convergência | [EV] `convergiu()` nos dois |
| FR-123-004 | sem produção/protocolo | [EV] diff só no teste/docs |
| SC-123-003 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
