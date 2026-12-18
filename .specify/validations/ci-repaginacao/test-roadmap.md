# Test roadmap — ci-repaginacao (098)

Escopo: FR-098-1..7 / T002–T006 (`specs/098-ci-repaginacao/`).
Pré-condições: worktree própria em `origin/dev` (`c0339c6`); sem display.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `python3 scripts/ci/classificar_dominios.py --self-test` | `self-test PASS (18 casos)` | sim |
| 2 | Fixtures por pipe: docs-only, shared, desconhecido | `false`, `true`, `true` | sim |
| 3 | Parse YAML do workflow | jobs `changes/gates/rust-gate/rust`; `rust` `always()`; `rust-gate` condicional; triggers com `schedule` | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest → fmt; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=93 gaps=0` (baseline +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Inspeção visual | **N/A** — sem mudança de UI; mídia didática em `docs/media/feature-098/` | N/A |
| 7 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 8 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |
| 9 | Canário shared | este PR (toca `.github/**`/`scripts/ci/**`) executa `rust-gate` | sim (remoto) |
| 10 | Canários docs-only e vermelho plantado | pós-merge (T009): docs-only pula e agregador verde; vermelho plantado falha o agregador | sim (remoto) |

Rollback: pré-merge, abandonar a branch; pós-merge, reverter o merge em `dev` (volta ao workflow anterior, sem migração de dados).
