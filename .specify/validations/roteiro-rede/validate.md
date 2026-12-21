# Validate (R4) - roteiro-rede (125)

**Status**: aprovado - **Data**: 2026-12-21

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-125-001 | 4 cenários no documento | [EV] seções 1-4 |
| FR-125-002 | comando/esperado/registro por cenário | [EV] texto |
| FR-125-003 | nota de distinção do Godot | [EV] primeira linha |
| FR-125-004 | sem código | [EV] diff docs-only |
| FR-125-005 | comandos do head | [EV] lidos de examples/cliente |
| SC-125-002 | gate | [EV] 6 gates Python PASS; agregado Rust no CI (ver evidence) |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
