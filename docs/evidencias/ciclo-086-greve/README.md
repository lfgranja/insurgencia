# Ciclo 086 — screenshots antes/depois (Greve Geral)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = binário da base `4478bf7` (target próprio da cópia); “depois” =
binário deste ciclo. Mesmo viewport (1280×720), frame 90 e `--bots`.
O delta provado é a fileira de slots: 7 slots pronta no antes; 8 no
depois, com `U Greve 3277t` e barra mínima após o cast real do cenário
descartável (nível 6 + vida resetada por frame só na cópia; comando
`greve_geral` agendado no PNJ mais próximo ≤25m). Recortes são ampliações
da fileira derivadas dos frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: 7 slots, todos `pronta` | `67d56d8888c3744b47378126c6606cfe0c82f266e8136547bea93657c72af861` |
| `depois.png` | Frame integral pós-mudança: 8º slot `U Greve 3277t`; painel mostra nv6 do cenário | `fb8a512d745856850ef10ea932bd61405f5fa3a972ad16bf597ae046aa59e0ed` |
| `antes-recorte.png` | Recorte da fileira no antes (7 slots) | `e65429d0d8a3435ffa9b6389ada517c13cc3dee74ee73f95a216728f7915ec83` |
| `depois-recorte.png` | Recorte da fileira no depois: `U Greve 3277t` legível | `f221cc02d984128bed2aaf55e90154d6675e10985b87c4a064434c697d2df2e1` |

## Notas honestas

- O texto do evento no feed não aparece nos frames (`Evento: —` nos dois):
  o sinal é consumido bem antes do frame 90 nesta venue — o rótulo dele é
  provado pelo teste unitário da lib, não pela captura.
- A inoperância não tem marca visual própria (cadências congeladas só se
  provam comportamentalmente, nos testes do `sim`); a cena 3D não foi
  composta (só a câmera de UI no alvo da cópia).
- Originais descartáveis em `~/.cache/cap086/{antes,depois}.png` (fora do git).
