# Test roadmap — discurso-inspirador (092)

Escopo: FR-092-1..6 / T002–T007 (`specs/092-discurso-inspirador/`).
Pré-condições: worktree própria em `origin/dev` (3487783); sem display (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 209 testes: 204 anteriores + 5 novos (moral em aliados/Súditos e não fora; movimento ×1,2 e expiração; Súdito panfletando; guardas/recarga/silêncio; hash) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 testes (rótulos e âncoras da fileira de 13) | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 26 ações na whitelist, 20 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (296) → fmt; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=87 gaps=0` (baseline de converge +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (1280×720, frame 90, tick fixo, cenário `discurso`) + 640×480 do depois | antes 12 slots, depois 13 slots (1ª barra x 140→98); a 640px a fileira compacta (56/4/792) cabe | sim (venue headless) |
| 7 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 8 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em
`dev` (token sai da whitelist, morais somem do hash, multiplicador e
propaganda extra somem; fileira volta a 12 slots; sem migração de dados).
