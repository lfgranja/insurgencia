# Evidence — roteiro-cliente-rede (106)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/roteiro-106`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede` no head final
   → 15 tests run: 15 passed, 0 skipped, incluindo `coleta_legitima_por_roteiro_credita_materiais` (330 ticks; ~11,3–11,6 s conforme carga; reexecutado também pela ACR).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh` no head final
   → 395 tests run: 395 passed, 0 skipped; `verify.sh: ALL STAGES OK` (o autor observou `ALL STAGES OK`; a ACR reexecutou a suíte completa em `d471e07`).
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- Ambos os clientes convergem no hash do servidor.
- `materiais(coletor) >= 10` (dois ciclos de 3 s após a coleta legítima no ponto).
- `materiais(outro) == 0` e `outro.id != 0`.
- `posicao_final` do coletor em `(-4, 4)` (a rota chegou ao destino planejado).

## Nota de processo

O primeiro `./verify.sh` deste ciclo saiu `EXIT=101` (2 lints `cast_possible_wrap` no teste); corrigido e reexecutado com sucesso. O exit code do wrapper de shell não é o do gate: sempre ler o `EXIT=` do log.
