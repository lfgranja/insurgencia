# Analyze (137) - read-only

- **A1 [MÉDIO]**: `focused=false` pode ser ignorado pelo winit em X11/Wayland (`bevy_window` documenta). Mitigação aplicada: `set_minimized(true)` + `AlwaysOnBottom`. Residual `[NV]` depende do compositor.
- **A2 [BAIXO]**: `--primeiro-plano` e `--minimizado` juntos seriam ambíguos. Resolvido: `--minimizado` sempre vence (mais seguro).
- **A3 [BAIXO]**: `main()` passou do limite de 100 linhas do clippy; resolvido extraindo `plugin_janela` e `captura_dos_argumentos`.
- **A4 [BAIXO]**: a captura precisa da superfície da janela; `visible=false` foi rejeitado (Opção C).
- Nenhum CRITICAL/HIGH.
