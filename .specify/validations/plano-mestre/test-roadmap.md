# Test roadmap — plano-mestre (094)

Escopo: FR-094-1..5 / T002–T007 (`specs/094-plano-mestre/`).
Pré-condições: worktree própria em `origin/dev` (1b1b3b0); sem display (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 218 testes: 213 anteriores + 5 novos (canalização com teto de 3, interrupção com meia-carga, redução de dano de PNJ, guardas/recarga, hash) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 testes (`TOTAL_SLOTS_HUD` como fonte única; âncoras 48/4/792 e 76/8/1268) | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 28 ações na whitelist, 21 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (305) → fmt; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=89 gaps=0` (baseline +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (1280×720, tick fixo, cenário `plano`) | antes 14 slots; depois 15 slots (`5 Plano`) dentro da janela | sim (venue headless) |
| 7 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 8 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em
`dev` (token sai da whitelist, campos somem do hash, fileira volta a 14
slots; sem migração de dados).
