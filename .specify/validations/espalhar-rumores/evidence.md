# Evidence — espalhar-rumores (084)

Head: `feature/084-espalhar-rumores` (base `origin/dev` @ `c450406`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-sim --test simulacao espalhar_rumores` | 10 passed (área/elite/atribui/recarga/guardas+forjado/fase/desempate/sozinho/expiração/hash) | PASS `[EV]` | — |
| P2 | `cargo test -p insurgencia-sim -p insurgencia-servidor`; `cargo nextest run -p insurgencia-cliente --lib` | sim/servidor verdes; lib 34 passed (geometria 079 com 596px) | PASS `[EV]` | — |
| P3 | Headless `--bots` frame 90 1280×720 sem janela: antes (base, cenário `viver`) × depois (cenário `rumores` com cast real) | Antes: 6 slots; depois: `Z Rumores 186t` com barra parcial | PASS `[EV]` | `docs/evidencias/ciclo-084-rumores/{antes,depois,antes-recorte,depois-recorte}.png` |
| P4 | `./verify.sh` | `ALL STAGES OK` (259 testes) `[EV]`; clippy cliente/sim `-D warnings` limpo `[EV]` | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado na cópia descartável,
`ScheduleRunnerPlugin`, `Screenshot::image` em render target `COPY_SRC`,
`DISPLAY`/`WAYLAND_DISPLAY` removidos). Cenários e patches só na cópia
(`/home/luis/.cache/cap084/`), nunca versionados. Nenhuma janela aberta no
display do operador neste ciclo. Cena 3D não composta: a confusão não tem
marca visual nos cones; a prova comportamental é a suíte do `sim`.
