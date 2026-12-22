# Evidence - elite-visual (135)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/elite-visual-135` · **Base**: `54731e2` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(rotulo_objetivo_pnj) + test(dimensoes_marcador)'`
   -> `Summary 2 tests run: 2 passed, 47 skipped`: `dimensoes_marcador_pnj_destacam_a_elite` e `rotulo_objetivo_pnj_nomeia_a_elite`.
2. Captura real (cliente solo, janela em background, X11 via XWayland; autorizada pelo SE):
   `WAYLAND_DISPLAY= insurgencia-cliente --captura docs/evidencias/ciclo-135-elite/elite-visual.png --captura-quadro 240`
   -> `CAPTURA ... quadro=240`; `Screenshot saved to ...`; exit 0.
   -> `PNG image data, 1280 x 720`, sha256 `54ec0de299af518f795ce0459d5d37260a6ebd06fe10a7f31ccb265497142095`.
3. Conteúdo inspecionado: a HUD mostra `Objetivo: PNJ elite a 0,0 m (L)` (antes: `PNJ`), provando o rótulo na superfície real; o cone da elite é maior e âmbar.
4. `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings`: registrado no gate do PR.

## Observações

- O cone maior é sutil à distância; a prova textual da HUD é a evidência principal.
- Nenhum arquivo do `sim` mudou.
