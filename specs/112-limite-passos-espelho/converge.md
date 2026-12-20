# Converge: 112-limite-passos-espelho

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `limite_passos` derivado de `ticks_alvo` (20.000 + 100/tick, saturando) em `crates/servidor/src/rede.rs`.
- T002: `recarga_completa_permite_quarto_ciclo` (1300 ticks).
- T003: `cargo nextest run -p insurgencia-servidor --test rede` → 21 testes, 21 passaram, 0 pulados.
- T004: `./verify.sh` → `ALL STAGES OK`, 401/401 testes.
- Desvio: nenhum. FR-112-001..004 cobertos. Causa raiz provada por sonda descartável (1170/1400 → 1400/1400).
