# Test roadmap — rotas-comerciais (099)

- **Escopo**: FR-099-1..8 no crate `sim`, mais regressão do workspace.
- **Pré-condições**: worktree sobre `origin/dev` com as mudanças do PR; toolchain 1.99.1; sem serviços externos.
- **Passos**:
  1. `cargo test -p insurgencia-sim --test simulacao rotas` → 12 testes novos verdes.
  2. `cargo nextest run --workspace` → suíte completa verde.
  3. `./verify.sh` → `ALL STAGES OK`.
  4. Gates Python: `check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `hub_docs_gate.py`, `check_asset_manifest.py`.
- **Superfícies**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `crates/servidor/tests/cli.rs`.
- **Automatização**: 100% (sem captura visual; sem superfície de usuário).
- **Rollback**: reverter o commit/PR; nenhum estado persistido ou migração.
