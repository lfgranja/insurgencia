# Validate (R4) — conexao-crate (115)

**Status**: aprovado · **Data**: 2026-12-20

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-115-001 | `insurgencia-rede` com `protocolo` e `rede` | [EV] compila e 51/51 |
| FR-115-002 | reexport + CLI | [EV] exemplos/testes via reexport; `--ticks` coberto pelos testes do CLI |
| FR-115-003 | sem regra/campo | [EV] nenhum arquivo de `sim` no diff |
| FR-115-004 | `Cargo.lock` | [EV] atualizado no PR |
| FR-115-005 | gate | [EV] `ALL STAGES OK` |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
