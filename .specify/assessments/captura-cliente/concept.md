# Concept: captura interna do cliente (126)

## Opções

- **A - Captura externa (import/x11grab)**: já falhou (preto) e depende da sessão do operador.
- **B - Xvfb**: falha present-mode em Bevy windowed (documentado). Não repetir.
- **C - Captura interna via Bevy Screenshot** (recomendada): `--captura <arquivo>` + `--captura-quadro N`; o sistema conta quadros, spawna `Screenshot::primary_window()`, grava com `save_to_disk` e encerra com `AppExit`. Timeout aborta se a janela nunca renderizar.

## Recomendação

C: usa a API do próprio renderizador, funciona sob Wayland/XWayland, sem dependência nova, e o PNG vira evidência versionável.
