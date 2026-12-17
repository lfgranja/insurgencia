# Test roadmap — a-revolta (093)

Escopo: FR-093-1..5 / T002–T007 (`specs/093-a-revolta/`).
Pré-condições: worktree própria em `origin/dev` (76da230); sem display (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 213 testes: 209 anteriores + 4 novos (invocação/expiração/custo/sinal; ataque a inimigo sem ferir aliado; guardas/recarga/nível/silêncio; hash) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 testes (rótulo do feed, âncoras da fileira de 14) | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 27 ações na whitelist, 20 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (300) → fmt; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=88 gaps=0` (baseline +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (1280×720, tick fixo, cenário `revolta`) | antes 13 slots, depois 14 slots (1ª barra desloca 42px) | sim (venue headless) |
| 7 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 8 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em
`dev` (token sai da whitelist, paramilitares somem do hash, fileira volta a 13
slots; sem migração de dados).
