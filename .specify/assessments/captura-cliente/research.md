# Research: captura interna do cliente (126)

1 eixo: como capturar o quadro do cliente sem depender do servidor gráfico.

## Evidência primária

- `bevy_render-0.20.1/src/view/window/screenshot.rs` (lido do registro local em 2026-12-21): `Screenshot::primary_window()` cria o componente; `save_to_disk(path)` devolve observador de `ScreenshotCaptured`; `ScreenshotPlugin` é adicionado por `WindowRenderPlugin` (logo, parte de `DefaultPlugins`).
- `bevy_app-0.20.1/src/app.rs`: `AppExit` é `Message` com `Success`/`Error(NonZero<u8>)` e `AppExit::error()`.
- `AGENTS.md` (venue provado): captura externa sob XWayland sai preta; Xvfb falha present-mode; venue headless é cópia descartável.

## Conclusão

A captura deve ler o render target da própria janela (readback) e ser disparada por um contador de quadros no cliente; nenhuma dependência nova.
