# Validate (R4) — espectador-compartilhado (118)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-118-001 | `novo(servidor, ticks_alvo)` | [EV] teste |
| FR-118-002 | `espelho()`/`encerrar()`/`Drop` | [EV] teste |
| FR-118-003 | `Mundo: Clone` | [EV] compila e é usado pelo clone |
| FR-118-004 | tick final | [EV] `espelho.tick == TICKS` |
| FR-118-005 | sem regra/campo | [EV] só derive e módulo novo |
| SC-118-003 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
