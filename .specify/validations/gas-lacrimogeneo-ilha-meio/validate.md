# Validate (R4) — 064 gás lacrimogêneo na entrada escalonada

**Veredito: aprovado.** Gate autoritativo do ALVO executado ao vivo no worktree
`.specify/queue/worktrees/cycle-064` (branch
`feature/064-gas-lacrimogeneo-ilha-meio`, base `7652a4a`), com roteiro completo
registrado em `evidence.md`.

## Confirmado (`[EV]`, 2026-12-07)

| Item | Comando | Resultado |
|:--|:--|:--|
| Compilação do workspace | `cargo check --locked --workspace --all-targets` | exit 0 |
| Aceitação do ciclo | `cargo test -p insurgencia-sim --test simulacao` | 136 passed, 0 failed |
| Paridade do CLI | `cargo test -p insurgencia-servidor --test cli` | 12 passed, 0 failed |
| Conversões do cliente | `cargo test -p insurgencia-cliente --lib` | 10 passed, 0 failed |
| Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | exit 0 |
| Formatação | `cargo fmt --all -- --check` | exit 0 |
| Gate agregado | `./verify.sh` | `verify.sh: ALL STAGES OK` · 192 testes passed |
| Governança | cinco gates Python de `scripts/ci/` | 5/5 PASS |
| Sonda CLI | servidor com três sinais na janela | hash por tick, exit 0 |

## Limitações

- A HUD do cliente foi verificada por inspeção de código e compilação
  (`cargo check --all-targets`), não visualmente: a máquina não tem display.
- O caminho temporal do gás (janela expirando entre tentativas) é coberto pelos
  testes determinísticos do núcleo, não pela CLI, que agenda todo o stdin no
  tick 0.

A revisão independente (0.4) devolveu `MINOR`; os achados corrigíveis foram
corrigidos e revalidados no gate acima antes desta aprovação, e os testes de
borda correspondentes foram adicionados.

R4 aprovado. R7 pode ser promovido.
