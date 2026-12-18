# Evidence — modulo-runtime (095)

- **Worktree**: `.specify/queue/worktrees/ciclo-095` (branch `feature/095-modulo-runtime`)
- **Head verificado localmente**: `8ac73dc` (base `origin/dev` `7cff146`, mesclada em `37503ce`; commits seguintes do PR são só documentação/evidência, e a CI roda no head final)
- **Data**: 2026-12-18T11:44Z
- **Ambiente**: Linux sem display; toolchain `1.99.1` (rust-toolchain.toml); nenhuma mudança de UI.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-contratos` | `manifesto`: 11 passed; `protocolo`: 7 passed; 0 failed | PASS |
| 2 | `cargo test -p insurgencia-sim` | 229 passed; 0 failed (suíte de integração) | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 23 passed (6 unit + 17 CLI); 0 failed | PASS |
| 4 | `./verify.sh` | `ALL STAGES OK` — check, clippy `-D warnings`, nextest 323/323, fmt | PASS |
| 5 | 5 gates Python (`scripts/ci/`) | sdd-completeness PASS (91 specs, 0 gaps); DAG PASS (91/883/341/0); task-ids PASS (0 dup); converge PASS (70 baselined); hub-docs PASS (0/0) | PASS |
| 6 | Inspeção visual | N/A — sem mudança de UI no cliente; mídia didática em `docs/media/feature-095/` | N/A |
| 7 | ACR independente | 0 blockers; 1 major + 9 minors corrigidos em `8ac73dc`; achados postados no PR | PASS |
| 8 | CI remoto no head exato + recheck pré-merge | `[NV]` até observar `gates` + `rust` success no head exato do PR (run IDs no PR) | [NV] |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em `dev`
(a CLI volta a `--ticks N` apenas; sem migração de dados).
