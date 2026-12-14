# Evidence — carga-piquete (087)

Head: `feature/087-carga-piquete` (base `origin/dev` @ `d96d17d`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test --locked -p insurgencia-sim --test simulacao` | 190 passed — 5 novos: `carga_desloca_conjurador_e_empurra_no_corredor`, `carga_respeita_largura_do_corredor`, `carga_guards_e_recarga` (incl. NaN/silêncio/nível), `lentidao_limita_mover_e_expira`, `hash_estado_cobre_carga_piquete` `[EV]` | PASS `[EV]` | — |
| P2 | `cargo test --locked -p insurgencia-servidor -p insurgencia-contratos -p insurgencia-exportacao -p insurgencia-metricas`; `cargo test --locked -p insurgencia-cliente --lib` | servidor 20 passed (6 bin + 14 CLI; contagens 22/18) `[EV]`; contratos/exportacao/metricas verdes `[EV]`; lib 36 passed (destino puro, rótulo do feed, geometria 764px) `[EV]` | PASS `[EV]` | — |
| P3 | Headless `--bots` frame 90 1280×720 sem janela: antes (base `d96d17d`) × depois (cenário `carga`, cast real no frame 10) | Antes: 8 slots `pronta`; depois: `X Carga 160t` com barra parcial + feed `Evento: Carga de Piquete: empurrão em linha` | PASS `[EV]` | `docs/evidencias/ciclo-087-carga/{antes,depois,antes-recorte,depois-recorte}.png` |
| P4 | `./verify.sh`; 5 gates Python (`scripts/ci/check_*.py` + `hub_docs_gate.py`) | `ALL STAGES OK` (nextest: 274 passed) `[EV local]`; gates 5/5 PASS (83 specs/0 gaps; DAG 812 tarefas/0 ciclos; IDs únicos; converge 62/62; hub-docs 0/0) `[EV]` | PASS `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado na cópia descartável,
`ScheduleRunnerPlugin`, `Screenshot::image` em render target da UI
(`COPY_SRC`), `DISPLAY`/`WAYLAND_DISPLAY` removidos; binários de cópias
distintas com targets separados — o “antes” precisou de limpeza de
fingerprint dos crates locais após reuso de target da cópia “depois”
(mesma armadilha do ciclo 086), detectada pela contagem de slots 9≠8 e
corrigida antes da captura válida). Cenários/patches só nas cópias
(`~/.cache/cap087/`), nunca versionados. Nenhuma janela aberta no
display do operador neste ciclo. CI remoto no head exato do PR é a
perna (i) da tríade — verde local não a substitui.
