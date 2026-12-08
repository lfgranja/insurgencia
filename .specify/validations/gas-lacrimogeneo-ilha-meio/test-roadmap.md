# Roteiro de testes — 064 gás lacrimogêneo na entrada escalonada

**Superfície**: Núcleo determinístico (`insurgencia-sim`), CLI headless
(`insurgencia-servidor`) e cliente Bevy (HUD). Não há UI web; a verificação
visual da HUD não é possível nesta máquina (sem display), o que está registrado
em `evidence.md`.

**Pré-condições**: worktree `.specify/queue/worktrees/cycle-064` na branch
`feature/064-gas-lacrimogeneo-ilha-meio`; Rust 1.99.1 via `rust-toolchain.toml`.

| # | Passo | Comando / ação | Resultado esperado | Automatizável? |
|--:|:--|:--|:--|:--|
| 1 | Compilar workspace | `cargo check --locked --workspace --all-targets` | exit 0, sem erros | sim |
| 2 | Sim: aceitação do ciclo | `cargo test -p insurgencia-sim --test simulacao` | 136 passed, 0 failed | sim |
| 3 | CLI: paridade e recusas | `cargo test -p insurgencia-servidor --test cli` | 12 passed, 0 failed | sim |
| 4 | Cliente: conversões | `cargo test -p insurgencia-cliente --lib` | 10 passed, 0 failed | sim |
| 5 | Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | exit 0 | sim |
| 6 | Formatação | `cargo fmt --all -- --check` | exit 0 | sim |
| 7 | Gate autoritativo | `./verify.sh` | `verify.sh: ALL STAGES OK` | sim |
| 8 | Gates de governança | cinco scripts de `scripts/ci/` | 5/5 PASS | sim |
| 9 | Sonda CLI ponta a ponta | servidor com três sinais dentro da janela | hash por tick, sem gás | sim |
| 10 | HUD do cliente | inspeção de código + `cargo check` | linha `Gás lacrimogêneo` presente | parcial (sem display) |

**Rollback**: reverter o commit da feature em `dev` restaura o contrato anterior
de janela de sincronia; nenhum dado persistido é afetado.

**Capturas**: saídas de terminal coladas em `evidence.md`.
