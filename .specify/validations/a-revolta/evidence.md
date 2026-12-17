# Evidence — a-revolta (093)

Head base: `origin/dev=76da230`. Worktree: `.specify/queue/worktrees/ciclo-093`, branch `feature/093-a-revolta`.
Sessão: `20261217T220232Z-ciclo-093-revolta` ("Insurgência - ciclo 093 a revolta").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` | 213 passed (209 + 4 novos) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 39 passed | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (27 ações; 20 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **300 passed, 0 skipped** → fmt; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python | `sdd-completeness: PASS (spec_dirs=88 gaps=0 ...)`; DAG/IDs/converge/hub-docs PASS | PASS |
| 6 | Captura headless 1280×720 (tick fixo, cenário `revolta`) | Depois mostra os 14 slots com `4 Revolta 3220t` e o evento "A Revolta: paramilitares convocados" no feed; antes com 13 slots. Inspeção direta da imagem (medidas automáticas de barras são ruidosas). Paramilitares não têm malha 3D no protótipo | PASS |
| 7 | ACR independente | (preencher) | pendente |
| 8 | CI remoto no head exato + recheck | (preencher) | pendente |
