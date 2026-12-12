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
| `depois-800.png` | 800×600 (modo compacto <900px): feed oculto, slots elevados ao centro, painel com teto de 58% — zero sobreposição entre caixas primárias | `6578023cf940c07f6f2f2e6f7be5c2a31f2c4349dcebe7e7a44b127802f94bee` |
| `depois-800-sincronia.png` | 800×600 com sincronia aberta: medidor deslocado à direita do painel (caixa ≈353–587 por aritmética; painel termina em ≈346) — sem interseção; texto do painel contido no fundo pelo contêiner com clip | `e7baa10701f2f1f12507f16f71d5748d0b33e2d8a23b3c8f48023b92980a672c` |
| `depois-720.png` | 1280×720 (fator 1.0): layout do 074 inalterado — sem regressão | `4130c3f9a1f6a6b3880f123941282349bb364b3939ec7e5aa2684d9a4f7245e8` |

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
