# Evidence — cliente-rede (119)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/cliente-rede-119`

## Comandos e saídas observadas

1. `cargo build -p insurgencia-cliente` → `Finished dev profile`.
2. `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor 127.0.0.1:1`
   → exit 124 (timeout esperado); log termina em `Creating new window insurgencia-cliente`, sem panic.
3. `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` → `No issues found`.
4. `./verify.sh` → `Summary [ 213.814s] 406 tests run: 406 passed (2 slow), 0 skipped`; `ALL STAGES OK`.
5. Gates Python e CI do ALVO: registrados no head final do PR.

## Limitação

O resultado visual do modo conectado (render do espelho) não foi capturado: [NV] nesta sessão, conforme C2 do `decision.md`.
