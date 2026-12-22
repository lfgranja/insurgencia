# Converge: 127-lan-virtual

Append-only.

## 2026-12-22 - implementação

- T001: script criado com `unshare -rmn`, dois netns, veth, servidor/cliente de exemplo e propagação de exit.
- T002/T003: execução real registrada em `.specify/validations/lan-virtual/evidence.md`.
- T004: roteiro atualizado (cenário 3b) e artefatos SDD.
- T005: mídia e gates.
- Desvio: nenhum. FR-127-001..006 cobertos.

## 2026-12-22 - retificação (ACR do 273)

- O venue usa `unshare -rn` (user+net namespaces), não `-rmn`: não há mount namespace no script.
