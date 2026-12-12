# Ciclo 080 — screenshots antes/depois (patrulha dos bots)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`,
câmera 2D para render target e `Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY`
removidos. A cena 3D não entra no alvo (só UI) — capturas de layout,
declaradamente. “Antes” = binário do ciclo 079 com `--bots` (bots 7–10
parados e sem marcadores); “depois” = binário deste ciclo com `--bots` em
frame avançado (180). A prova de movimento determinístico é o harness da
lib (tick-a-tick); a captura mostra os marcadores já em deslocamento.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-com-bots.png` | 1280×720 com `--bots` pré-mudança: minimapa só com marcadores 0–4 e nós; bots 7–10 invisíveis | `88ce494183e0e2f82f6b9d720e1e95fab0497b2cdf55be2b88eeee87234ca0b3` |
| `depois-com-bots.png` | 1280×720 com `--bots` pós-mudança (frame 180): marcadores 7–10 coloridos ao redor da ilha central, em patrulha (64px de cor por marcador, medido por pixel; 0 no antes) | `760600445730653f195948e70fb85512014254c978bf183d9dc3d66c43d23956` |
| `depois-sem-bots.png` | 1280×720 sem a flag (regressão): byte-idêntico ao `depois-720.png` do ciclo 075 — nenhum marcador novo visível | `4130c3f9a1f6a6b3880f123941282349bb364b3939ec7e5aa2684d9a4f7245e8` |

## Notas honestas

- Os bots 7–10 não têm avatar 3D nem molduras — sua única existência
  visível é o marcador no minimapa (e o rótulo `(espelho, sem rede)` do 077).
- A GUI decide 1×/frame e avança 0–4 ticks/frame: o deslocamento exato na
  captura é ilustrativo; a prova é o harness tick-a-tick da lib.
- Originais descartáveis em `~/.cache/cap074/out/hl080-*.png`; esta pasta é
  a cópia versionada.
