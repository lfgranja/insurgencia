# Converge: 112-limite-passos-espelho

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `limite_passos` derivado de `ticks_alvo` (20.000 + 100/tick, saturando) em `crates/servidor/src/rede.rs`.
- T002: `recarga_completa_permite_quarto_ciclo` (1300 ticks).
- T003: `cargo nextest run -p insurgencia-servidor --test rede` → 21 testes, 21 passaram, 0 pulados.
- T004: `./verify.sh` → `ALL STAGES OK`, 401/401 testes.
- Desvio: nenhum. FR-112-001..004 cobertos. Causa raiz provada por sonda descartável (1170/1400 → 1400/1400).

## 2026-12-20 — ACR rodada 1 (PR 232) e correções

- Médio: a vacuidade do teste longo dependia do ritmo wall-clock. Correção: derivação extraída em `limite_passos_para` (função pura) com teste unitário determinístico (60/1400/negativo/saturação); alvo limitado a 1.000.000 de ticks para a trava seguir finita.
- Baixos/nits: tasks marcadas; cenário de sonda marcado como sonda-only na spec; docstring do renderer corrigida.
