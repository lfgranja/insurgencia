# Test roadmap - elites (130)

- **Escopo**: semeadura de elites no espelho.
- **Pré-condições**: worktree sobre `origin/dev`.
- **Passos**:
  1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(elite_inicial)'`
  2. `cargo nextest run -p insurgencia-sim -E 'test(espalhar_rumores_confunde_area_e_elite_metade)'`
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `crates/sim/src/lib.rs`, `crates/cliente/src/{lib,main}.rs`.
- **Automatização**: 100% automatizado.
- **Rollback**: reverter o commit (API aditiva).
