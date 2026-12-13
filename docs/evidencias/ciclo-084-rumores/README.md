# Ciclo 084 — screenshots antes/depois (Espalhar Rumores)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = binário da base `c450406`; “depois” = head deste ciclo. Mesmo
viewport (1280×720), frame 90 e `--bots` nos dois runs. O delta provado é a
fileira de slots: 6 slots no antes; 7 no depois, com `Z Rumores 186t` e
barra de recarga parcial após o cast real do cenário descartável (nível 3
forçado + comando `espalhar_rumores` agendado no PNJ mais próximo ≤10m;
vida resetada por frame só na cópia, para o slot não cair no estado morto).
Os recortes são ampliações da fileira derivadas dos frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: fileira com 6 slots terminando em `I Fuga pronta` | `16c5bcc442554f36fbd2723f45a5c5e3a57aae74f512ee08a83cc6b20e38aaca` |
| `depois.png` | Frame integral pós-mudança: 7º slot `Z Rumores 186t` com barra parcial; demais slots intactos | `459f9e8d40c36fb8e24ea3cf7f8fbbf965d75603ba55648e0362eced90937fc5` |
| `antes-recorte.png` | Recorte da fileira no antes (6 slots) | `1c4f3f5ed1c9d43b66cc84821e65e4ca363a48c6eb2de42a0618f770b286f45f` |
| `depois-recorte.png` | Recorte da fileira no depois: `Z Rumores 186t` legível | `b1a7ed3a69d5a567c26d4456366aafe0962cf1da34dda8c72cfe39651863102a` |

## Notas honestas

- A cena 3D não foi composta nestas capturas (só a câmera de UI no alvo da
  cópia descartável); a confusão não tem marca visual própria nos cones —
  a prova comportamental são os testes de integração do `sim` (PNJ confuso
  fere o vizinho e nunca o jogador) e o slot em recarga acima.
- Originais descartáveis em `~/.cache/cap084/{antes,depois}.png` (fora do git).
