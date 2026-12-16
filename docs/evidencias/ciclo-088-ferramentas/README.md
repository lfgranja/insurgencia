# Ciclo 088 — screenshots antes/depois (Ferramentas Agrícolas)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = árvore de `origin/dev` (`198ee8d`) em cópia própria; “depois”
= binário deste ciclo. Mesmo viewport (1280×720), frame 90 e `--bots`;
cenário descartável força nível 2 e agenda `ferramentas_agricolas` no
frame 10 (só na cópia).

Medição por pixels (barras verdes dos slots, script do ciclo): **9
grupos** no antes (x 266–1013 = fileira de 764px) e **10 grupos** no
depois (x 224–1055 = fileira de 848px). Recortes são ampliações da
fileira derivadas dos frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: 9 slots | `7ec79c91ab5a7f3453e5fba94f4331e4a230dfb880a495fadec0919546b92b37` |
| `depois.png` | Frame integral pós-mudança: 10 slots (10º `O Ferram.`) | `58c669cd3d4a9d4f39e4b3431e9b821233ec4f4ccc1b3912428254fdfd2695cc` |
| `depois-640.png` | 640×480 (janela mínima de aceite): fileira de 10 slots **cortada** — limitação medida, ver abaixo | `5532d8d9197b1d827a726eed05fc89aa5ae441489f910765873b3c733834051b` |
| `antes-recorte.png` | Recorte 2× da fileira no antes (9 slots) | `02b1f1471a37f234ce313ad57f1b3255c9a4aa5c6629c78ff50ecf3cbbb0f074` |
| `depois-recorte.png` | Recorte 2× da fileira no depois (10 slots) | `3cac790b20799f9c81594c0c132839c1e116bee4aaeb47a0cf60b0209d4f4382` |
| `depois-640-recorte.png` | Recorte 2× a 640px: corte à direita | `9dbb7f6912af57ed3725a259526ce78f4576fba07333b4f970530acbff94272e` |

## Notas honestas

- **Limitação conhecida a 640px de largura**: a fileira de 10 slots
  mede 848px de layout → 661px físicos a fator 0,78, acima dos 640px
  da janela mínima; a captura de 640×480 mostra o corte. Não é
  corrigido neste ciclo (exigiria encolhimento responsivo dos slots);
  precedente de limitação documentada: 800×600 no ciclo 074. Em
  1280×720 não há corte.
- O rótulo do 10º slot é dinâmico (postura corrente, `nome_postura_agricola`);
  o texto exato na captura é pequeno e sua leitura fina é provada
  pelos testes unitários da lib, não pela imagem.
- A cena 3D não foi composta (só a câmera de UI no alvo da cópia); os
  efeitos da Enxada/Familiaridade são provados comportamentalmente
  nos testes do `sim`.
- No depois o painel mostra `nv2` do cenário descartável (nível forçado
  só na cópia).
- Originais descartáveis em `/tmp/opencode/cap088/` (fora do git).
