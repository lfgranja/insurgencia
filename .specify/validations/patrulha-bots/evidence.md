# Evidence — patrulha-bots (080)

Head: `feature/080-patrulha-bots` (base `origin/dev` @ `9038dc0`). Selos:
`[EV]` comando+saída; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo nextest run -p insurgencia-cliente --lib -E 'test(patrulha) or test(bots) or test(comandos_bots)'` | 4 passed: guardas da patrulha, lote sem vazamento p/ líderes, contenção 20 ticks, `bots_vencem_*` (077) intacto | PASS `[EV]` | — |
| P2 | Harness tick-a-tick (testes da lib) | Bots 7–10 mudam de posição dentro de `|x|≤120,|y|≤90`; partida completa vence com hash igual entre 2 runs | PASS `[EV]` | — |
| P3 | Headless `--bots` 1280×720: antes (079, frame 120) × depois (frame 180) | Depois: marcadores 7–10 visíveis no minimapa (64px de cor cada, medido por pixel); antes: 0px | PASS `[EV]` | `docs/evidencias/ciclo-080-patrulha/{antes-com-bots,depois-com-bots}.png` |
| P4 | Headless sem flag 1280×720 frame 120 | Byte-idêntico ao 720p do 075 (`4130c3f9…`) — nenhum marcador novo | PASS `[EV]` | `depois-sem-bots.png` |
| P5 | `./verify.sh` + 5 gates Python + ACR | Local: `ALL STAGES OK` `[EV]`; 5/5 gates PASS `[EV]`; ACR: ver relatório do PR | PASS local `[EV]` | PR (URL no relatório) |

## §venue

Todas as capturas são headless sem janela (Winit desabilitado, render
target + `Screenshot::image`, `DISPLAY`/`WAYLAND_DISPLAY` removidos),
cópia descartável com patch de captura não versionado. Nenhuma janela foi
aberta no display do operador neste ciclo. A captura prova os marcadores;
o movimento determinístico é provado pelo harness da lib tick-a-tick.
