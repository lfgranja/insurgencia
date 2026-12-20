# Converge: 109-gas-escalonado-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ServidorRede::vida(peer_id)`.
- T002: `entrada_pingada_aplica_gas_na_rede` (320 ticks).
- T003: `cargo nextest run -p insurgencia-servidor --test rede` → 19 testes, 19 passaram, 0 pulados.
- T004: `./verify.sh` → `ALL STAGES OK`, 399/399 testes.
- Desvio: nenhum. FR-109-001..005 cobertos.
