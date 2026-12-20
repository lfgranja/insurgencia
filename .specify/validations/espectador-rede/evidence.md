# Evidence — espectador-rede (116)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/espectador-116`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`
   → `Summary [ 98.245s] 52 tests run: 52 passed (1 slow), 0 skipped`, incluindo `espectador_espelha_sem_enviar_comandos`.
2. `cargo clippy -p insurgencia-rede --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 117.403s] 404 tests run: 404 passed (1 slow), 0 skipped`; `verify.sh: ALL STAGES OK`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- O espectador converge no hash do servidor.
- `comandos_aplicados == 0` (nada enviado).
- `mundo().tick == ticks_alvo`.
