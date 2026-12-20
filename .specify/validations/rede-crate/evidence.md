# Evidence — rede-crate (114)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/rede-114`

## Comandos e saídas observadas

1. `cargo check -p insurgencia-servidor --all-targets` → compila (163 crates; Cargo.lock regenerado com o crate novo).
2. `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`
   → `Summary [ 97.285s] 51 tests run: 51 passed (1 slow), 0 skipped`.
3. `./verify.sh`
   → `Summary [ 115.247s] 403 tests run: 403 passed (1 slow), 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
4. Gates Python e CI do ALVO: registrados no head final do PR.

## Observações

- `protocolo.rs` migrou por `git mv` (histórico preservado); seus testes inline rodam no crate novo.
- Nenhum arquivo de `crates/sim` no diff.
