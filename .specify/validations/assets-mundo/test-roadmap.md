# Test roadmap - assets do mundo (138)

## Escopo

- Nó, alavanca e ponto de coleta renderizados com os GLB de `mapas/`, mantendo sincronização, rotação/cor do Nó e captura.

## Pré-condições

- Toolchain 1.99.1; sessão com display (Wayland/XWayland) para o readback da captura.
- `cargo build -p insurgencia-cliente`.

## Passos

1. `cargo test -p insurgencia-cliente --lib modelo_mundo` → 1 passed.
2. `WAYLAND_DISPLAY= insurgencia-cliente --captura docs/evidencias/ciclo-138-mundo/depois.png --captura-quadro 240` → `JANELA minimizada=true focada=false` + `Screenshot saved`.
3. Mesmo comando no código base → `antes.png` (par idêntico).
4. `./verify.sh` → `ALL STAGES OK`.

## Superfícies

- Log de console, PNG de captura, gate.

## Automatização

- Passos 1 e 4 automatizados; 2/3 semi (janela real minimizada).

## Rollback

- Reverter o commit; sem estado persistido.
