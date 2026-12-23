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
- Limites honestos: o winit pode ignorar `focused=false` em X11/Wayland; a janela é criada e só depois minimizada (Startup), então há um intervalo curto antes da minimização. `AlwaysOnBottom` só vale em X11 e permanece após restaurar a janela (por desenho; use `--primeiro-plano` para trabalhar à frente).
- O log `JANELA` registra o modo **pedido** (derivado dos argumentos), não o estado do compositor; o PNG prova que o render funciona no modo padrão, não que a janela estava minimizada. O venue desta captura é XWayland (`WAYLAND_DISPLAY=`).
