# Validate (R4) — entrada-rede (121)

**Status**: aprovado · **Data**: 2026-12-21

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-121-001 | `novo_com_fila` | [EV] teste |
| FR-121-002 | ramo em `mover_jogador` | [EV] código; visual [NV] |
| FR-121-003 | 0,5 m por envio | [EV] código |
| FR-121-004 | solo idêntico | [EV] fila default None; 410/410 no gate |
| FR-121-005 | sem regra/campo | [EV] nenhum arquivo de `sim` no diff |
| SC-121-001 | gate | [EV] `ALL STAGES OK` |
| SC-121-002 | teste da variante | [EV] PASS |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`). O aceite visual é [NV] (C2 do decision).
