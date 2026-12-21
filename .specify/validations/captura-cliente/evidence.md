# Evidence - captura-cliente (126)

**Data**: 2026-12-21 · **Worktree**: `.specify/queue/worktrees/captura-cliente-126` · **Base**: `7636c9f` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(captura)'`
   -> `Summary [0.073s] 5 tests run: 5 passed, 41 skipped`
2. `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings`
   -> `Finished dev profile ... in 6.62s` (sem warnings)
3. Execução conectada real (janela em background, X11 via XWayland, autorizada pelo SE):
   `servidor_rede 900 1 127.0.0.1:7777` + `WAYLAND_DISPLAY= insurgencia-cliente --servidor=127.0.0.1:7777 --captura docs/evidencias/ciclo-126-captura/cliente-conectado.png --captura-quadro 240`
   -> cliente: `CAPTURA docs/evidencias/ciclo-126-captura/cliente-conectado.png quadro=240`
   -> cliente: `Screenshot saved to docs/evidencias/ciclo-126-captura/cliente-conectado.png` (23:10:18) e saída própria (AppExit::Success)
   -> arquivo: `PNG image data, 1280 x 720, 8-bit/color RGB, non-interlaced` (589070 bytes, sha256 `5816319dafdcb77c7135562a41e0dda286744988bc963a35514db88322d2073e`)
4. Conteúdo inspecionado: cena 3D + HUD completa com `P1 - você (espelho)` e peers do espelho do servidor - prova visual do modo conectado (8.2/8.3), antes `[NV]`.

## Observações

- A captura externa (`import`/`x11grab`) sob XWayland continua inútil (preto); a captura interna lê o render target.
- Com a janela **minimizada** o renderizador pode não entregar o quadro: uma execução salvou, outra ficou presa até o timeout abortar (comportamento esperado do `CAPTURA FALHOU`). Para capturar, rode a janela em background **sem** `--minimizado`.
- A execução em LAN física (8.4) permanece manual (duas máquinas).
