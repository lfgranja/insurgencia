# Ciclo 089 — screenshots antes/depois (Sabotagem Estrutural)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = árvore de `origin/dev` (`f62a854`, pós-088) em cópia própria;
“depois” = binário deste ciclo. Mesmo viewport (1280×720), frame 90 e
`--bots`; cenário descartável força nível 6, Materiais 30 e posiciona o
jogador a 2 m de um Nó, agendando `sabotagem_estrutural` no frame 10
(só na cópia).

Medição por pixels (barras verdes dos slots, script do ciclo): **10
grupos** no antes (x 224–1055 = fileira de 848px, pós-088) e **11
grupos** no depois (x 182–1028; fileira de 932px = 11×76 + 10×8 + 16,
com a 11ª barra parcial após o cast; a primeira barra em x=182 confere
com (1280−932)/2+8). Recortes são ampliações da fileira derivadas dos
frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: 10 slots | `2b0dd9eb2b8dbbac526ab952bdeeee253f666469adb3d0c15a6030be6b025b54` |
| `depois.png` | Frame integral pós-mudança: 11 slots (11º `1 Sabot.`) | `41b319584ce15b348efb1738a64848f1ffa48d20ba423c6f93e416405738b552` |
| `antes-recorte.png` | Recorte 2× da fileira no antes (10 slots) | `7cf2a6538cef4fcf9f2ac4bbf1fc6de37afb11c36bcf95bfbf14ce429cce2d89` |
| `depois-recorte.png` | Recorte 2× da fileira no depois (11 slots) | `c55d60ec53a172d65330db51659b1ea9078321dd75192633cb150f283e4c6cf4` |

## Notas honestas

- O texto exato do 11º slot (progresso da canalização `Sabotando: N/120`
  ou recarga `1 Sabot. Nt`) é pequeno demais para leitura fina na
  imagem; é provado pelos testes unitários da lib
  (`rotulo_canalizacao_sabotagem`) e pela suíte do `sim`. A captura
  prova a presença do 11º slot e da fileira de 924px.
- A cena 3D não foi composta (só a câmera de UI no alvo da cópia); o
  dano, a inoperância e os cancelamentos são provados
  comportamentalmente nos testes do `sim`.
- No depois o painel mostra `nv6` e Materiais 30 do cenário descartável
  (forçados só na cópia).
- A 640px de largura a fileira de 11 slots (932px de layout) é cortada
  ainda mais que a de 10 slots do 088 — a limitação medida do 088
  persiste e piora ~84px; não testada de novo por captura neste ciclo.
- Originais descartáveis em `/tmp/opencode/cap089/` (fora do git).
