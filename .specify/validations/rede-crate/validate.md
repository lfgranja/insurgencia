# Validate (R4) — rede-crate (114)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-114-001 | crate `insurgencia-rede` com `protocolo` | [EV] compila e testes do protocolo rodam nele |
| FR-114-002 | reexport no `servidor` | [EV] `crate::protocolo` e `insurgencia_servidor::protocolo` seguem usados |
| FR-114-003 | sem regra/campo | [EV] nenhum arquivo de `sim` no diff |
| FR-114-004 | `Cargo.lock` | [EV] atualizado no PR |
| FR-114-005 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
