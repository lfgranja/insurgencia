# Test roadmap — ferramentas-agricolas (088)

Escopo: FR-088-1..6 / T002–T007 (`specs/088-ferramentas-agricolas/`).
Pré-condições: worktree própria em `origin/dev` (198ee8d); toolchain do
`rust-toolchain.toml`; sem display necessário (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 196 testes: 190 anteriores + 6 novos (alternância/custo/recarga/sinal; guardas+silêncio; Enxada em jogador; Enxada em PNJ + cadência 4/5; Familiaridade no Delta; hash) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 37 testes: rótulo de postura, rótulo do feed com sufixo, geometria 848px | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 23 ações na whitelist, 18 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (281) → fmt `--check`; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=84 gaps=0` (baseline de converge +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (cópia descartável, Winit desabilitado, `CAPTURE_SCENARIO=ferramentas`) | antes: 9 grupos verdes (764px); depois: 10 grupos (848px) e 10º slot com a postura; cena 3D não composta | sim (venue headless) |
| 7 | ACR independente (agente de contexto limpo, sem autoavaliação) | achados registrados no PR; blocker determinístico ⇒ corrigir e re-revisar (teto 2 rounds) | não |
| 8 | CI remoto no head exato do PR (`gh pr checks`) + recheck pré-merge | `gates` + `rust` success no head SHA | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge
em `dev` (token sai da whitelist, campos somem do hash, fileira volta a
9 slots/764px; sem migração de dados).
