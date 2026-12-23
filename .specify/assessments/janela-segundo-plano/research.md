# Research - janela em segundo plano

## Fontes (locais, primárias na API instalada)

- `bevy_window-0.20.1/src/window.rs`: `Window` tem `focused`, `window_level` (`WindowLevel::{Normal, AlwaysOnTop, AlwaysOnBottom}`) e `visible`; o doc diz que `focused=false` na criação é **não suportado em X11/Wayland** pelo winit e que `window_level` é não suportado em Wayland.
- `bevy_winit-0.20.1/src/winit_windows.rs:124`: o atributo de criação é `.with_active(window.focused)` - o pedido de não-foco chega ao winit.
- `bevy_window`/`bevy_winit`: `set_minimized(true)` é aplicado em runtime (já era o `--minimizado`).
- Evidência do próprio repo (2026-12-22): `--captura` funciona com a janela minimizada (`JANELA minimizada=true` + `Screenshot saved`), então a captura não exige primeiro plano.

## O que muda

- O padrão passa a ser minimizado + `focused=false` + `AlwaysOnBottom`, com `--primeiro-plano` explícito para foco.

## O que não muda

- `sim`, rede, protocolo, HUD e o readback da captura.
