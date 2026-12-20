# Converge: 107-captura-topo-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `captura_legitima_da_ilha_topo_pela_rede` em `crates/servidor/tests/rede.rs` (test-only; nenhum arquivo de produção muda).
- T002: `cargo nextest run -p insurgencia-servidor --test rede` → 16 testes, 16 passaram, 0 pulados.
- T003: `./verify.sh` → `ALL STAGES OK`, 396/396 testes.
- Desvio: nenhum. FR-107-001..005 cobertos.
