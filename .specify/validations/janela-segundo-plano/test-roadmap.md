# Test roadmap - janela em segundo plano (137)

## Escopo

- Modo de janela padrão em segundo plano e `--primeiro-plano` explícito; captura no modo padrão.

## Pré-condições

- Toolchain 1.99.1; sessão com display (Wayland/XWayland) para o readback da captura.
- `cargo build -p insurgencia-cliente`.

## Passos

1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(janela_so_abre)'` → 1 passed.
2. `WAYLAND_DISPLAY= target/debug/insurgencia-cliente --captura docs/evidencias/ciclo-137-janela/janela.png --captura-quadro 240` → log `JANELA minimizada=true focada=false`, `CAPTURA …` e PNG gravado.
3. `./verify.sh` → `ALL STAGES OK`.

## Superfícies

- Log de console, PNG de captura, gate.

## Automatização

- Passos 1 e 3 automatizados; passo 2 semi (janela real minimizada).

## Rollback

- Reverter o commit; sem estado persistido.
