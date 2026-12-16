# Evidence — sabotagem-estrutural (089)

Head base: `origin/dev=f62a854`. Worktree: `.specify/queue/worktrees/ciclo-089`, branch `feature/089-sabotagem-estrutural`.
Sessão: `20261216T132109Z-ciclo-089-sabotagem` ("Insurgência - ciclo 089 sabotagem estrutural").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` (2026-12-16) | 200 passed (196 anteriores + 4 novos: completion com dano/inoperância/sinal; 4 cancelamentos; guardas+recarga+nível+silêncio; hash) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 38 passed (rótulo do feed, rótulo de canalização com clamp, geometria 924px) | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (24 ações na whitelist; 19 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **286 passed, 0 skipped** → fmt `--check`; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python (`scripts/ci/`) | `sdd-completeness: PASS (spec_dirs=85 gaps=0 baselined=0 strict_from=88)`; DAG/IDs/converge (files=63 baselined=63)/hub-docs PASS | PASS |
| 6 | Captura headless (cópia descartável, Winit off, `CAPTURE_SCENARIO=sabotagem`, 1280×720, frame 90, `--bots`) | Medição por pixels: antes **10** grupos verdes (x 224–1055 = 848px); depois **11** grupos (x 182–1028; 11ª barra parcial após o cast). Cena 3D não composta | PASS |
| 7 | ACR independente (agente `general`, contexto limpo, sem autoavaliação; sessão `ses_d80d254a4ffeDyDEIz48RJPWP0`) | 1 blocker de governança (baseline de converge → atualizado), 1 médio (Materiais durante a canalização → completion agora exige saldo e cancela), 4 lows (Nó inoperante, largura 932, guarda de resultado, testes de cancelamento) e 2 advisories (spec corrigida; Escudo cancelando mantido por decisão) — todos tratados | PASS após rodada |
| 8 | CI remoto no head exato do PR + recheck pré-merge | (preencher) | pendente |

Capturas versionadas em `docs/evidencias/ciclo-089-sabotagem/` (README com venue e hashes).
