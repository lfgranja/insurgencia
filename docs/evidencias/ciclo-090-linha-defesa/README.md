# Ciclo 090 — screenshots antes/depois (Linha de Defesa)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e `Screenshot::image` sobre render target da UI (`COPY_SRC`); `DISPLAY`/
`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do operador.
“Antes” = árvore de `origin/dev` (`19fe212`, pós-089) em cópia própria;
“depois” = binário deste ciclo. Mesmo viewport (1280×720), frame 90 e
`--bots`; cenário descartável força nível 6, Materiais 15 e agenda
`linha_defesa` no frame 10 (só na cópia).

Medição por pixels (barras verdes dos slots, script do ciclo): **11
grupos** no antes (x 182–1097 = fileira de 932px, pós-089) e **12
grupos** no depois (x 140–1066; fileira de 1016px = 12×76 + 11×8 + 16,
com a 12ª barra parcial após o cast; a primeira barra em x=140 confere
com (1280−1016)/2+8). Recortes são ampliações da fileira derivadas dos
frames integrais.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Frame integral pré-mudança: 11 slots | `a39835d63833fc31097f67f2e5344e7468394a9a664a253599b4486cd7635cda` |
| `depois.png` | Frame integral pós-mudança: 12 slots (12º `2 Linha`) | `ff4ca691c769afedb7da71f059bf7c6924c95858b9a20d90174006538c440920` |
| `antes-recorte.png` | Recorte 2× da fileira no antes (11 slots) | `2c4d3d3ac290ef09c71bd87aab80158f50627e83821457e9684d0d95f5364871` |
| `depois-recorte.png` | Recorte 2× da fileira no depois (12 slots) | `d84bb0fe1081e503e22c8414c445781934b1e7e3e06cd81f50a094ef8b976919` |

## Notas honestas

- O marcador 3D da linha (cubo fino no mundo) **não aparece** na captura:
  o alvo headless compõe apenas a câmera de UI, como nos ciclos anteriores.
  O bloqueio de passagem e a resistência são provados
  comportamentalmente nos testes do `sim`; a captura prova o 12º slot e a
  fileira de 1016px.
- O texto fino do 12º slot é provado pelos testes unitários da lib e do
  `sim`, não pela imagem.
- No depois o painel mostra `nv6` e Materiais 15 do cenário descartável
  (forçados só na cópia).
- A 640px de largura a fileira de 12 slots é cortada mais ainda que a de
  11 slots do 089 — limitação medida nos ciclos 088/089, piorada em ~84px;
  não testada de novo por captura neste ciclo.
- Originais descartáveis em `/tmp/opencode/cap090/` (fora do git).
