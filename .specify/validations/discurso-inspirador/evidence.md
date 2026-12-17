# Evidence — discurso-inspirador (092)

Head base: `origin/dev=3487783`. Worktree: `.specify/queue/worktrees/ciclo-092`, branch `feature/092-discurso-inspirador`.
Sessão: `20261217T000000Z-ciclo-092-discurso` ("Insurgência - ciclo 092 discurso inspirador").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 209 passed (204 + 5 novos) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 passed | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (26 ações; 20 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **296 passed, 0 skipped** → fmt; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python | `sdd-completeness: PASS (spec_dirs=87 gaps=0 ...)`; DAG/IDs/converge (`files=65`)/hub-docs PASS | PASS |
| 6 | Captura headless 1280×720 (tick fixo, cenário `discurso`) + 640×480 | antes: 12 barras cheias, 1ª em x=140; depois: 12 cheias + 13ª parcial, 1ª em x=98 (−42 = metade dos 84px); a 640px o texto da fileira fica em 20–635 (cabe, margem ~5px) | PASS |
| 7 | ACR independente | (preencher) | pendente |
| 8 | CI remoto no head exato + recheck | (preencher) | pendente |

Capturas em `docs/evidencias/ciclo-092-discurso/`; mídia didática em `docs/media/feature-092/`.
