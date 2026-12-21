# Evidence — entrada-rede (121)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/fila-120` (reaproveitada)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(espectador_compartilhado_com_fila)'`
   → PASS em 2,093 s (jogador em (0.5, 0.3) no espelho).
2. `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor=127.0.0.1:1` → exit 124 (esperado), 0 panics.
3. `cargo clippy -p insurgencia-cliente -p insurgencia-rede --all-targets -- -D warnings` → sem achados.
4. `./verify.sh` → `Summary [ 213.230s] 410 tests run: 410 passed (2 slow)`, `ALL STAGES OK` (após fmt).
5. Gates Python e CI do ALVO: registrados no head final do PR.

## Limitação

O movimento conectado exibido no cliente é [NV] sem venue de captura: o smoke prova que o modo conectado inicia sem panic.
