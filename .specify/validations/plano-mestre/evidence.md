# Evidence — plano-mestre (094)

Head base: `origin/dev=1b1b3b0`. Worktree: `.specify/queue/worktrees/ciclo-094`, branch `feature/094-plano-mestre`.
Sessão: `20261217T233823Z-ciclo-094-plano-mestre` ("Insurgência - ciclo 094 plano mestre").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 218 passed (213 + 5 novos) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 passed | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (28 ações; 21 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **305 passed, 0 skipped** → fmt; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python | `sdd-completeness: PASS (spec_dirs=89 gaps=0 ...)`; DAG/IDs/converge/hub-docs PASS | PASS |
| 6 | Captura headless 1280×720 (tick fixo, cenário `plano`) | antes 14 slots; depois 15 slots com `5 Plano` dentro da janela (inspeção direta da imagem) | PASS |
| 7 | ACR independente | (preencher) | pendente |
| 8 | CI remoto no head exato + recheck | (preencher) | pendente |

Capturas em `docs/evidencias/ciclo-094-plano/`; mídia didática em `docs/media/feature-094/`.
