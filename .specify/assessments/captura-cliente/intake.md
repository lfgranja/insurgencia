# Intake: captura interna do cliente (126)

**Desvios:** nenhum.

## Vozes

- **Fonte (limitação de venue)**: sob Wayland/XWayland, `import`/`x11grab` do root capture não leem a janela Vulkan (PNG preto); o venue headless do spike 006 é uma cópia descartável, não versionável como prova do modo conectado (`AGENTS.md`, ciclos 073-094).
- **Operador**: quer evidência visual real do cliente conectado sem depender de sessão X11 nativa nem roubar foco.
- **Captura (código atual)**: `crates/cliente/src/main.rs` não tem flag de captura; `bevy_render 0.20.1` já traz `Screenshot::primary_window()`, `save_to_disk` e `ScreenshotPlugin` em `DefaultPlugins` (`bevy_render-0.20.1/src/view/window/screenshot.rs`); `AppExit` é `Message` (`MessageWriter<AppExit>`).

## Restate neutro

O cliente renderiza o mundo conectado, mas não existe forma automatizada e versionável de gravar o quadro renderizado como imagem.

## NEEDS CLARIFICATION

Nenhuma.
