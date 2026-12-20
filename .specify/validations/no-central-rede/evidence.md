# Evidence — no-central-rede (113)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/no-113`

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede -E 'test(conversao_de_no)'`
   → PASS em 88,936 s.
2. `cargo clippy -p insurgencia-servidor --all-targets -- -D warnings` → `cargo clippy: No issues found`.
3. `./verify.sh`
   → `Summary [ 109.267s] 403 tests run: 403 passed (1 slow), 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Asserções do teste novo

- `resistencia_ideologica() == RESISTENCIA_INICIAL - 30` (= 70).
- Nó 1 convertido em `nos_estado()`.
- Nenhuma divergência nos dois clientes.
