# Ciclo 075 — screenshots antes/depois (escala responsiva)

Par obrigatório de PR de UI/UX (regra em `AGENTS.md`). Venue: **headless
sem janela** — cópia descartável com Winit desabilitado,
`ScheduleRunnerPlugin`, câmera 2D para render target e
`Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY` removidos. A cena 3D não
entra no alvo (só UI) — capturas de layout, declaradamente. O “antes”
800×600 é a captura foreground do ciclo 074 (mesmas superfícies, sem escala).

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-800.png` | 800×600 no 074: painel alto sobrepõe minimapa/feed; slots sobre minimapa e recursos; textos garbled | `b649f69501f3a1f3e0b4176995a03e0cb57431cb174f35e6ff63ab64eca812c8` |
| `depois-800.png` | 800×600 (modo compacto <900px): feed oculto, slots elevados ao centro, painel com teto de 58% — zero sobreposição entre caixas primárias | `519849cf2d039531a784c321737cb5b2d8f6f09d6f6904897be409476e3ce32b` |
| `depois-800-sincronia.png` | 800×600 com sincronia aberta: medidor deslocado à direita do painel (caixa x≈436–670 por medição de pixels; painel termina em ≈349) — sem interseção | `80373dfbca556ace83251c6d6d31177911c617efaa47799f90d42b6a98443873` |
| `depois-720.png` | 1280×720 (fator 1.0): layout do 074 inalterado — sem regressão | `9692cfe24dcd08db96713eb98a7d8893ece48f7b454825dbdc58cc6ceda229a3` |

## Notas honestas

- A 800×600 o texto efetivo fica ~14px (18×0,78): é o trade-off proporcional
  documentado na spec (o piso de 18px vale a ≥900px, viewport default).
- As barras dos slots “H Vandal.”/“E Armad.” desalinham verticalmente
  (rótulos de 2 linhas) — cosmético, sem sobreposição entre superfícies.
- No headless, a largura da janela primária não existe; a cópia de captura
  lê `CAPTURE_W` como fallback do sistema responsivo (hack só na cópia
  descartável, não versionado). No app real quem manda é `Window::width()`.
- Originais em `~/.cache/cap074/out/hl075-*.png` (descartáveis); esta pasta
  é a cópia versionada.
