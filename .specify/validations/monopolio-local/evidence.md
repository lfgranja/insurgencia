# Evidence — monopolio-local (097)

- **Worktree**: `.specify/queue/worktrees/ciclo-097` (branch `feature/097-monopolio-local`)
- **Head na execução**: `HEAD_DO_PR` (base `origin/dev` `6b15e03`)
- **Data**: 2026-12-18
- **Ambiente**: Linux sem display; toolchain `1.99.1`; nenhuma mudança de UI.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim --test simulacao monopolio` | `6 passed; 0 failed` (229 filtrados) | PASS |
| 2 | `./verify.sh` | `ALL STAGES OK` — check, clippy `-D warnings`, nextest **329/329**, fmt | PASS |
| 3 | 5 gates Python (`scripts/ci/`) | sdd-completeness PASS (92 specs, 0 gaps); DAG PASS (92/892/341/0); task-ids PASS (0 dup); converge PASS (71 baselined); hub-docs PASS (0/0) | PASS |
| 4 | Inspeção visual | N/A — sem mudança de UI no cliente; mídia didática em `docs/media/feature-097/` | N/A |
| 5 | ACR independente | `[NV]` até os achados serem postados no PR | pendente |
| 6 | CI remoto no head exato + recheck pré-merge | `[NV]` até observar `gates` + `rust` success no head exato do PR | pendente |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em `dev`
(a ação sai do registro; sem migração de dados).
