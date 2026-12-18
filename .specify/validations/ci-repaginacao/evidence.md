# Evidence — ci-repaginacao (098)

- **Worktree**: `.specify/queue/worktrees/ciclo-098` (branch `feature/098-ci-repaginacao`)
- **Head verificado localmente**: commits do ciclo na branch (SHA no PR); base `origin/dev` `c0339c6`
- **Data**: 2026-12-18
- **Ambiente**: Linux sem display; toolchain `1.99.1`; sem mudança de UI.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 scripts/ci/classificar_dominios.py --self-test` | `self-test PASS (18 casos)` | PASS |
| 2 | Fixtures por pipe (docs-only / shared / desconhecido) | `false` / `true` / `true` | PASS |
| 3 | Parse YAML do workflow | jobs `changes,gates,rust-gate,rust`; `rust` `always()`; `rust-gate` condicional; triggers `pull_request,push,schedule` | PASS |
| 4 | `./verify.sh` | `ALL STAGES OK` — check, clippy `-D warnings`, nextest **329/329**, fmt | PASS |
| 5 | 5 gates Python (`scripts/ci/`) | sdd-completeness PASS (93 specs, 0 gaps); DAG PASS (93/901/341/0); task-ids PASS (0 dup); converge PASS (72 baselined); hub-docs PASS (0/0) | PASS |
| 6 | Inspeção visual | N/A — sem mudança de UI; mídia didática em `docs/media/feature-098/` | N/A |
| 7 | ACR independente | `[NV]` até os achados serem postados no PR | pendente |
| 8 | CI remoto no head exato + recheck pré-merge | `[NV]` até observar `gates` + `rust` success no head exato do PR | pendente |
| 9 | Canário shared | este PR toca `.github/**` e `scripts/ci/**` ⇒ `rust-gate` executado (run ID no PR) | pendente |
| 10 | Canários docs-only e vermelho plantado | pós-merge (T009), com run IDs no PR/ledger | pendente |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em `dev`
(workflow volta ao formato anterior; sem migração de dados).
