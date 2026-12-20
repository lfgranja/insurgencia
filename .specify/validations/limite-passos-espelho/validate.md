# Validate (R4) — limite-passos-espelho (112)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-112-001 | limite derivado | [EV] código + sonda comparativa |
| FR-112-002 | partida longa com 4º ciclo | [EV] `recarga_completa_permite_quarto_ciclo` |
| FR-112-003 | sem sim/protocolo | [EV] diff só `servidor`/testes/docs |
| FR-112-004 | 20 testes anteriores | [EV] 21/21 verdes |
| SC-112-003 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`). Sem mudança canônica no GDD.
