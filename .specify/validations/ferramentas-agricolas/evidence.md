# Evidence — ferramentas-agricolas (088)

Head base: `origin/dev=198ee8d`. Worktree: `.specify/queue/worktrees/ciclo-088`, branch `feature/088-ferramentas-agricolas`.
Sessão: `20261216T104622Z-ciclo-088-ferramentas` ("Insurgência - ciclo 088 ferramentas agrícolas").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` (2026-12-16) | 196 passed (190 anteriores + 6 novos: alternância/custo/recarga/sinal; guardas+silêncio; Enxada em jogador; Enxada em PNJ + cadência 4/5 + retorno; Familiaridade no Delta; hash) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 37 passed (rótulo de postura, rótulo do feed com sufixo, geometria 848px) | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (23 ações na whitelist; 18 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **281 passed, 0 skipped** → fmt `--check`; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python (`scripts/ci/`) | `sdd-completeness: PASS (spec_dirs=84 gaps=0 baselined=0 strict_from=88)`; `work-order-dag: PASS`; `task-id-uniqueness: PASS`; `converge-append-only: PASS (files=63 baselined=63)`; `hub-docs-gate: PASS (0 errors, 0 warnings)` | PASS |
| 6 | Captura headless (cópia descartável, Winit off, `CAPTURE_SCENARIO=ferramentas`, 1280×720, frame 90, `--bots`) | Medição por pixels: antes **9** grupos verdes (x 266–1013 = 764px); depois **10** grupos (x 224–1055 = 848px). Extra a 640×480: fileira **cortada** (661px físicos > 640) — limitação medida e documentada | PASS (limitação registrada) |
| 7 | ACR independente (agente `general`, contexto limpo, sem autoavaliação; sessão `ses_d81411717ffekefhVZXEHpigLk`) | 1 blocker de governança (baseline de converge) + 2 médios + lows; todos tratados: baseline atualizado, captura produzida, overflow documentado, lows corrigidos | PASS após rodada |
| 8 | CI remoto no head exato do PR (`gh pr checks`) + recheck pré-merge | `gates` + `rust` success no head SHA do PR | PASS |

Capturas versionadas em `docs/evidencias/ciclo-088-ferramentas/` (README com venue e hashes).
