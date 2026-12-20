# Evidence — mundo-semeado-rede (104)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/mundo-semeado-104`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 8.714s] 13 tests run: 13 passed, 0 skipped`, incluindo `mundo_semeado_captura_forjada_nao_avanca` (2,177 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings`
   → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 12.732s] 393 tests run: 393 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- Ambos os clientes convergem no hash do servidor sobre o mundo semeado.
- `progresso_alavancas()` não vazio e todo progresso = 0 após a captura forjada.
- `ilhas_capturadas()` vazio ao fim da partida.
