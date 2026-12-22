# Converge: 130-elites

Append-only.

## 2026-12-22 - implementação

- T001: `adicionar_pnj_elite` e o privado `inserir_pnj` (sem mudança de comportamento do `adicionar_pnj`).
- T002: `PNJS_ELITE_INICIAIS = [1]` e `elite_inicial(id)` com teste de exatamente um.
- T003: seed dos `PNJS_INICIAIS` escolhe `adicionar_pnj_elite` quando `elite_inicial(id)`.
- T004: teste de rumores agora usa a API pública (60 vs 120 ticks).
- T005: mídia e gates.
- Desvio: nenhum. FR-130-001..005 cobertos.
