# Evidence — fila-comandos (120)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/fila-120`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(fila_de_comandos)'`
   → PASS em 2,069 s.
2. `cargo clippy -p insurgencia-rede --all-targets -- -D warnings` → sem achados após 2 correções.
3. `./verify.sh`
   → `Summary [ 212.372s] 409 tests run: 409 passed (2 slow), 0 skipped`; `verify.sh: ALL STAGES OK`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `posicao_final` = (0.5, 0.3): só o comando da fila produz isso (o mover padrão oscila em x).
- O cliente converge no hash do servidor.
