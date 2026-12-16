# Test roadmap — linha-defesa (090)

Escopo: FR-090-1..6 / T002–T007 (`specs/090-linha-defesa/`).
Pré-condições: worktree própria em `origin/dev` (19fe212); toolchain do
`rust-toolchain.toml`; sem display necessário (captura headless).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 204 testes: 200 anteriores + 4 novos (criação/interdição/expiração/hash; resistência lado/equipe/raio; guardas+recarga+nível; interseção de segmentos) | sim |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 38 testes: rótulo do feed, fileira 1016px, geometria | sim |
| 3 | `cargo test -p insurgencia-servidor` | 20 testes: 25 ações na whitelist, 20 exigem destino | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest (290) → fmt `--check`; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=86 gaps=0` (baseline de converge +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Captura headless antes/depois (cópia descartável, Winit desabilitado, `CAPTURE_SCENARIO=linha`) | antes: 11 grupos verdes (932px); depois: 12 grupos (1016px); marcador 3D não composto | sim (venue headless) |
| 7 | ACR independente (agente de contexto limpo, sem autoavaliação) | achados no PR; blocker determinístico ⇒ corrigir e re-revisar (teto 2 rounds) | não |
| 8 | CI remoto no head exato do PR (`gh pr checks`) + recheck pré-merge | `gates` + `rust` success no head SHA | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge
em `dev` (token sai da whitelist, `linhas_defesa` somem do hash, o
bloqueio e a resistência somem da validação/rota de dano, a fileira volta
a 11 slots/932px; sem migração de dados).
