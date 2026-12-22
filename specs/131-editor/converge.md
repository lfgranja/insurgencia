# Converge: 131-editor

Append-only.

## 2026-12-22 - implementação

- T001: `selo_conteudo` (SHA-256 + bytes) e `novo` (regras, mapa, personagens, manifesto selado).
- T002: `selar` recalcula, preserva campos desconhecidos, reordena em BTreeMap e confere com `conferir_modulo`.
- T003: bin com `novo`/`selar`, exit 0/2.
- T004: 5 testes de integração, incluindo `modulos/exemplo` (hash preservado).
- T005: mídia e gates.
- Desvio: nenhum. FR-131-001..006 cobertos.
