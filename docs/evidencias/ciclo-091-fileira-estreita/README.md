# Ciclo 091 — fileira de slots em janelas estreitas

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** (cópia descartável, Winit desabilitado, `ScheduleRunnerPlugin`,
`Screenshot::image` sobre render target da UI; `DISPLAY`/`WAYLAND_DISPLAY`
removidos), viewport 640×480, frame 90, `--bots`; antes = árvore de
`origin/dev` (`5a07a9a`), depois = binário desta correção. Nas cópias
descartáveis: o sistema responsivo lê `CAPTURE_W/H` como fallback da
janela (prática do ciclo 075, nunca versionada) e a simulação avança
**1 tick por frame** (o acumulador por wall-clock variava entre runs e
tornava o par incomparável).

Medição por pixel do texto dos rótulos na banda dos slots (y∈[320,360],
onde a fileira é elevada no modo compacto):

| Arquivo | Rótulos dos slots (x) | Corta na borda? | sha256 |
|---|---|---|---|
| `antes-640.png` | 39–639 | **sim** (encosta na borda de 640) | `57cbb9d180097b8ed7d9371e9bead743d27caff1f914228580286a0308de0b3f` |
| `depois-640.png` | 23–613 | não | `cf639c6debc2e065dcc9efe8f56d434988e81f2aaee3b9ffd37e1caa07b939be` |

Comparabilidade do par: a banda fora dos slots (y∈[400,440]) é
**idêntica** nas duas capturas (x 46–570, 91 colunas com texto), com o
tick fixo.

## Notas honestas

- À janela mínima de aceite (640px), a fileira de 12 slots a 76px ocupava
  792px físicos (fator 0,78) e era cortada; no modo compacto ela agora
  encolhe para slot 60 / gap 4 (780px de layout → ~608px físicos), com
  `max_width` de 96% só no compacto (o teto de 90% apertava em 576px) e
  rótulos a 14px ("Rumores" mede ~59px em 60px de slot), e cabe.
- A medição usa o texto dos rótulos (os trilhos são de cor composta e se
  confundem com o fundo da janela; as barras verdes esvaziam com casts
  dos bots).
- A 1280px nada muda (âncora de teste exata: 76/8/1016; `max_width` 90%).
- Originais descartáveis em `/tmp/opencode/cap091/` (fora do git).
