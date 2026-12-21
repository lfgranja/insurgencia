# Converge: 120-fila-comandos

Append-only.

## 2026-12-21 — implementação

- T001: `FilaComandos` (`Arc<Mutex<VecDeque<ComandoFila>>>`) com `nova`, `enviar` e `proximo` (`#[must_use]`) em `crates/rede/src/rede.rs`.
- T002: campo `fila` no `EstadoCliente`; `novo_com_fila`; consumo de 1 comando por frame; mover padrão desativado com fila presente.
- T003: `fila_de_comandos_dirige_a_rede` em `crates/servidor/tests/rede.rs` (posição final (0.5, 0.3)).
- T004: `./verify.sh` → `ALL STAGES OK`, 409/409 testes (2 lentos) após corrigir 3 chamadas de construtor e 2 lints.
- Desvio: 2 falhas de lint (`type_complexity`, `must_use`) e chamadas não migradas, corrigidas no ciclo. FR-120-001..005 cobertos.
