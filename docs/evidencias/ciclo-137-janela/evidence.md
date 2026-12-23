# Evidence - janela em segundo plano (137)

**Data**: 2026-12-23 · **Worktree**: `.specify/queue/worktrees/janela-segundo-plano-137` · **Base**: `origin/dev` `1085949`
**Venue**: sessão Wayland/XWayland (`DISPLAY=:0`), janela minimizada; captura interna `--captura`.

## Comandos e saídas [EV]

1. `cargo test -p insurgencia-cliente --lib janela_so_abre` → `1 passed, 50 filtered out`.
2. `WAYLAND_DISPLAY= insurgencia-cliente --captura docs/evidencias/ciclo-137-janela/janela.png --captura-quadro 240`:
   - `JANELA minimizada=true focada=false`
   - `CAPTURA docs/evidencias/ciclo-137-janela/janela.png quadro=240`
   - `Screenshot saved to docs/evidencias/ciclo-137-janela/janela.png`
3. `./verify.sh` → `ALL STAGES OK` (434 tests run: 434 passed, 1 skipped; check 8 s, clippy 3 s, testes 328 s, fmt 4 s).

## Observações

- `--primeiro-plano` não foi executado: abrir janela em primeiro plano exige ordem expressa do SWE; o comportamento é provado pelo teste puro.
- `focused=false` pode ser ignorado pelo winit em X11/Wayland; a mitigação é minimizar + `AlwaysOnBottom`. Residual `[NV]` por compositor.
