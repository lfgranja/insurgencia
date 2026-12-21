# Converge: 116-espectador-rede

Append-only.

## 2026-12-20 — implementação

- T001/T002: `sem_comandos` no `EstadoCliente`, `ClienteRede::novo_espectador` e `mundo()` em `crates/rede/src/rede.rs`.
- T003: `espectador_espelha_sem_enviar_comandos` em `crates/servidor/tests/rede.rs`.
- T004: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 52 testes, 52 passaram (1 lento).
- T005: `./verify.sh` → `ALL STAGES OK`, 404/404 testes (1 lento) após corrigir 1 lint `if_same_then_else`.
- Desvio: 1 falha de lint no primeiro gate, corrigida no ciclo (ramos fundidos). FR-116-001..005 cobertos.
