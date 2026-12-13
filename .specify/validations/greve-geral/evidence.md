# Evidence — greve-geral (086)

Head: `feature/086-greve-geral` (base `origin/dev` @ `4478bf7`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-sim --test simulacao greve` | 6 passed (cast/guardas/freeze PNJ/freeze armadilha/forjado/hash) | PASS `[EV]` | — |
| P2 | `cargo test -p insurgencia-sim -p insurgencia-servidor`; `cargo nextest run -p insurgencia-cliente --lib` | sim 185 passed, servidor 20 passed (6 bin + 14 CLI) `[EV]`; lib 35 passed (rótulo do sinal, helper de visibilidade, geometria 680px) `[EV]` | PASS `[EV]` | — |
| P3 | Headless `--bots` frame 90 1280×720 sem janela: antes (base, cenário `viver`) × depois (cenário `greve`, cast real) | Antes: 7 slots pronta; depois: `U Greve 3277t` com barra mínima. Feed `Evento: —` nos dois (sinal consumido antes) | PASS `[EV]` | `docs/evidencias/ciclo-086-greve/{antes,depois,antes-recorte,depois-recorte}.png` |
| P4 | `./verify.sh` + 5 gates Python + ACR | Ver relatório do PR (head exato) | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado na cópia descartável,
`ScheduleRunnerPlugin`, `Screenshot::image` em render target `COPY_SRC`,
`DISPLAY`/`WAYLAND_DISPLAY` removidos; binários de cópias distintas com
targets separados após colisão de fingerprint detectada e corrigida).
Cenários/patches só nas cópias (`~/.cache/cap086/`), nunca versionados.
Nenhuma janela aberta no display do operador neste ciclo.
