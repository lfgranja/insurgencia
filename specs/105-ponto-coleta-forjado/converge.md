# Converge: 105-ponto-coleta-forjado

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ServidorRede::materiais(peer_id)`.
- T002: teste `ponto_coleta_forjado_recusado_sem_credito` (120 ticks).
- T003: `cargo nextest run -p insurgencia-servidor --test rede` → 14 testes, 14 passaram, 0 pulados.
- T004: `./verify.sh` → `ALL STAGES OK`, 394/394 testes.
- Desvio: nenhum. FR-105-001..005 cobertos.
