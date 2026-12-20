# Evidence — limite-passos-espelho (112)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/probe-lag`

## Sonda (descartável, não mesclada)

- Partida de 1400 ticks, 2 clientes, limite atual: `ticks: 1170`, `divergiu: None`, `replay_pedidos: 0`, `completo: false`.
- Mesma partida, `limite_passos: 400_000`: `ticks: 1400`, `completo: true`, PASS (47,9 s).

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede`
   → `Summary [ 65.832s] 21 tests run: 21 passed, 0 skipped`, incluindo `recarga_completa_permite_quarto_ciclo` (45,278 s).
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 78.559s] 401 tests run: 401 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `materiais(coletor) >= 20` (prova o 4º ciclo pós-recarga).
- `materiais(outro) == 0`; os dois clientes convergem.
