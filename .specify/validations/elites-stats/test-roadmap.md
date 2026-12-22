# Test roadmap - elites-stats (133)

- **Escopo**: PV e dano de elites.
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `cargo nextest run -p insurgencia-sim -E 'test(elite_tem_pv_dobrado_e_causa_dano_dobrado)'`
  2. `cargo nextest run -p insurgencia-sim` (regressão dos goldens)
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`.
- **Automatização**: 100%.
- **Rollback**: reverter o commit (constantes de protótipo).
