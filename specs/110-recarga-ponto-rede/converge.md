# Converge: 110-recarga-ponto-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ponto_esgota_recarrega_e_volta_a_creditar` (1200 ticks) em `crates/servidor/tests/rede.rs` (test-only).
- T002: `cargo nextest run -p insurgencia-servidor --test rede` → 20 testes, 20 passaram, 0 pulados.
- T003: `./verify.sh` → `ALL STAGES OK`, 400/400 testes.
- Desvio: nenhum. FR-110-001..005 cobertos.
