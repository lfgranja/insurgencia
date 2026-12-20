# Evidence — roteiro-cliente-rede (106)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/roteiro-106`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 13.826s] 15 tests run: 15 passed, 0 skipped`, incluindo `coleta_legitima_por_roteiro_credita_materiais` (7,412 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 18.705s] 395 tests run: 395 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- Ambos os clientes convergem no hash do servidor.
- `materiais(coletor) >= 5` (crédito do ciclo de 3 s após a coleta legítima no ponto).
- `materiais(outro) == 0`.

## Nota de processo

O primeiro `./verify.sh` deste ciclo saiu `EXIT=101` (2 lints `cast_possible_wrap` no teste); corrigido e reexecutado com sucesso. O exit code do wrapper de shell não é o do gate: sempre ler o `EXIT=` do log.
