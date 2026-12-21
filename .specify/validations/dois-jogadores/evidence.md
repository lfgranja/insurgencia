# Evidence — dois-jogadores (123)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/dois-jogadores-123`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(dois_jogadores)'`
   → PASS em 2,403 s.
2. `./verify.sh`
   → `Summary [ 223.390s] 413 tests run: 413 passed (2 slow), 0 skipped`; `verify.sh: ALL STAGES OK`.
3. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- Espelho de A: posição final (0.5, 0); de B: (0, 0.5); ambos `convergiu()`.
