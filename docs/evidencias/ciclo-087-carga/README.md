# Ciclo 087 — screenshots antes/depois (Carga de Piquete)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = binário da base `d96d17d` (target próprio da cópia, após limpeza
de fingerprint dos crates locais); “depois” = binário deste ciclo. Mesmo
viewport (1280×720), frame 90 e `--bots`.
O delta provado é a fileira de slots: 8 slots `pronta` no antes; 9 no
depois, com `X Carga 160t` e barra parcial após o cast real do cenário
descartável (nível 3 + vida/Fôlego resetados por frame só na cópia;
comando `carga_piquete` agendado no frame 10 com destino +6 m em X).
Recortes são ampliações da fileira derivadas dos frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: 8 slots, todos `pronta` | `060284f72529c6d0e7e190ad4f2a06f24b856c05fa8fc4a34ea66aa9c350416c` |
| `depois.png` | Frame integral pós-mudança: 9º slot `X Carga 160t`; feed exibe o evento | `70bb0b410247aa06f810f779daf1cb979f35d0f323e6987cdf00befc4c9cda00` |
| `antes-recorte.png` | Recorte da fileira no antes (8 slots) | `f31dbbe99a387830b90b80bd0527e4b1f3918041dc7d65d3dd8e93fab095ba7d` |
| `depois-recorte.png` | Recorte da fileira no depois: `X Carga 160t` legível | `44de48de61bf5c8eb5f29908686cce041eeebcf4cdb3af846d29b9b7af2f678d` |

## Notas honestas

- O feed exibe `Evento: Carga de Piquete: empurrão em linha` no depois
  (cast no frame 10, janela de exibição de 300 ticks do HUD); o rótulo
  também é provado pelo teste unitário da lib.
- A cena 3D não foi composta (só a câmera de UI no alvo da cópia); o
  empurrão em si é provado comportamentalmente nos testes do `sim`.
- No depois o painel mostra `nv3` do cenário descartável (nível forçado
  só na cópia); no antes, o jogador local evolui naturalmente com bots.
- Originais descartáveis em `~/.cache/cap087/{antes,depois}.png` (fora do git).
