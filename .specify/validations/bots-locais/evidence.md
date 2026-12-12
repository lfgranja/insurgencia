# Evidence — bots-locais (077)

Head: `feature/077-bots-locais` (base `origin/dev` @ `4c22a02`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(bots) or test(comandos_bots)'` | 2 passed: `comandos_bots_so_age_no_no_com_nivel_e_uma_unica_vez`, `bots_vencem_a_partida_local_com_hash_reproduzivel` | PASS `[EV]` | — |
| P1b | `cargo nextest run -p insurgencia-cliente --lib` | 27 passed, 0 skipped `[EV]` | PASS `[EV]` | — |
| P2 | Harness tick-a-tick (teste `bots_vencem_*`) | `Vitoria` <4000 ticks; 2ª execução com mesmo `hash_estado()`/tick | PASS `[EV]` | — |
| P3 | `git diff --name-only` do ciclo | só `crates/cliente/src/{lib,main}.rs` (+docs/evidence) — `sim`/`servidor`/`contratos` intocados | PASS `[EV]` | — |
| P4 | Headless 1280×720, frame 120, sem janela (cópia descartável) | sem `--bots`: layout do 075 sem linha de bots; com `--bots`: `Bots locais: 7 (espelho, sem rede)` permanente, layout íntegro | PASS `[EV]` | `docs/evidencias/ciclo-077-bots/{antes-sem-bots-720,depois-com-bots-720}.png` |
| P5 | `./verify.sh` + 5 gates Python + ACR | `./verify.sh` → `ALL STAGES OK` (240 testes) `[EV]`; 5/5 gates Python PASS `[EV]`; ACR rodadas 1–2 sem blockers (advisories corrigidos) `[EV]`; CI remoto no head exato do PR (ver relatório) | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Capturas headless sem janela (Winit desabilitado, render target +
`Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos), cópia
descartável com patch de captura não versionado. Nenhuma janela aberta no
display do operador neste ciclo. A captura prova rótulo/layout; a partida
é provada pelo harness da lib (1 decisão/tick), não pela GUI (1/frame).
