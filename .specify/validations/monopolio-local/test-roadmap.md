# Test roadmap — monopolio-local (097)

Escopo: FR-097-1..6 / T001–T007 (`specs/097-monopolio-local/`).
Pré-condições: worktree própria em `origin/dev` (`6b15e03`); sem display.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim --test simulacao monopolio` | 6 testes novos PASS (compra/renda, recusas, recarga/ativo, coleta restrita, 1/tick, hash) | sim |
| 2 | `./verify.sh` | check → clippy `-D warnings` → nextest → fmt; `ALL STAGES OK` | sim |
| 3 | 5 gates Python (`scripts/ci/`) | `spec_dirs=92 gaps=0` (baseline +1), DAG/IDs/hub-docs PASS | sim |
| 4 | Inspeção visual | **N/A** — sem mudança de UI no cliente; mídia didática em `docs/media/feature-097/` | N/A |
| 5 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 6 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em `dev` (a ação sai do registro; sem migração de dados).
