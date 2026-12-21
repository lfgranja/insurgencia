# Converge: 121-entrada-rede

Append-only.

## 2026-12-21 — implementação

- T001: `EspectadorCompartilhado::novo_com_fila` (variante com `FilaComandos`).
- T002: `espectador_compartilhado_com_fila_dirige_o_servidor` em `crates/servidor/tests/rede.rs` (jogador em (0.5, 0.3)).
- T003: `FilaJogador`/`UltimoEnvioMovimento` e ramo de rede em `mover_jogador` (0,5 m por envio; sem mutação local no modo conectado).
- T004: `./verify.sh` → `ALL STAGES OK`, 410/410 testes (2 lentos) após corrigir 1 duplicação de atributo e 1 falha de fmt.
- Desvio: 2 falhas (atributo duplicado, fmt) corrigidas no ciclo. FR-121-001..005 cobertos.
