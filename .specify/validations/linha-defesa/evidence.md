# Evidence — linha-defesa (090)

Head base: `origin/dev=19fe212`. Worktree: `.specify/queue/worktrees/ciclo-090`, branch `feature/090-linha-defesa`.
Sessão: `20261216T150931Z-ciclo-090-linha-defesa` ("Insurgência - ciclo 090 linha de defesa").

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim` (2026-12-16) | 204 passed (200 anteriores + 4 novos: criação/interdição/expiração/hash; resistência lado/equipe/raio; guardas+recarga+nível; interseção de segmentos) | PASS |
| 2 | `cargo nextest run -p insurgencia-cliente --lib` | 38 passed (rótulo do feed, fileira 1016px, geometria) | PASS |
| 3 | `cargo test -p insurgencia-servidor` | 20 passed (25 ações na whitelist; 20 exigem destino) | PASS |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest **290 passed, 0 skipped** → fmt `--check`; `ALL STAGES OK` | PASS |
| 5 | 5 gates Python (`scripts/ci/`) | `sdd-completeness: PASS (spec_dirs=86 gaps=0 ...)`; DAG/IDs/converge/hub-docs PASS | PASS |
| 6 | Captura headless (cópia descartável, Winit off, `CAPTURE_SCENARIO=linha`, 1280×720, frame 90, `--bots`) | Medição por pixels: antes **11** grupos verdes (x 182–1097 = 932px); depois **12** grupos (x 140–1066; 12ª barra parcial). Marcador 3D não composto (só UI) | PASS |
| 7 | ACR independente (agente `general`, contexto limpo, sem autoavaliação; sessão `ses_d8069dd10ffeRck1Zxm8iw09yj`) | sem bloqueadores; 2 médios (semântica de interseção própria documentada; canalização de 1 s do GDD como adaptação declarada), 3 lows (hash isolado por mutação, contagens/comentários, doc do helper) e 3 advisories registrados | PASS após rodada |
| 8 | CI remoto no head exato do PR + recheck pré-merge | (preencher) | pendente |

Capturas versionadas em `docs/evidencias/ciclo-090-linha-defesa/` (README com venue e hashes).
