# Test roadmap — sabotagem-estrutural (089)

Escopo: FR-089-1..5 / T002–T007 (`specs/089-sabotagem-estrutural/`).
Pré-condições: worktree própria em `origin/dev` (f62a854); toolchain do
`rust-toolchain.toml`; sem display necessário (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 200 testes: 196 anteriores + 4 novos (canalização/completion; cancelamentos por mover/dano/silêncio/alvo convertido; guardas+recarga+nível+silêncio; hash) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 38 testes: rótulo do feed, rótulo de canalização (clamp), geometria 924px | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 24 ações na whitelist, 19 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (286) → fmt `--check`; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=85 gaps=0` (baseline de converge +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (cópia descartável, Winit desabilitado, `CAPTURE_SCENARIO=sabotagem`) | antes: 10 grupos verdes (848px); depois: 11 grupos (924px), com o 11º slot e a canalização no rótulo; cena 3D não composta | sim (venue headless) |
| 7 | ACR independente (agente de contexto limpo, sem autoavaliação) | achados no PR; blocker determinístico ⇒ corrigir e re-revisar (teto 2 rounds) | não |
| 8 | CI remoto no head exato do PR (`gh pr checks`) + recheck pré-merge | `gates` + `rust` success no head SHA | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge
em `dev` (token sai da whitelist, campos somem do hash, hooks de
cancelamento e completion somem, fileira volta a 10 slots/848px; sem
migração de dados).
