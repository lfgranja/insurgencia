# Ciclo 091 — fileira de slots em janelas estreitas

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** (cópia descartável, Winit desabilitado, `ScheduleRunnerPlugin`,
`Screenshot::image` sobre render target da UI; `DISPLAY`/`WAYLAND_DISPLAY`
removidos), viewport 640×480, frame 90, `--bots`; antes = árvore de
`origin/dev` (`5a07a9a`), depois = binário desta correção.

Medição por pixel dos **trilhos** dos slots (cor exata do fundo da barra,
presente em 100% da largura de cada slot, independente do preenchimento):

| Arquivo | Trilhos dos slots (x) | Corta na borda? | sha256 |
|---|---|---|---|
| `antes-640.png` | 29–638 | **sim** (638 ≈ borda de 640) | `4af0eb5e7e95a537ebb6643593feb3703543f08e9a19ae3303361a7dae5f2934` |
| `depois-640.png` | 29–605 | não | `cf0d2bd40b4c976189800b71f83b2958d2e173cb508a0b5d972dfd2061d9577c` |

## Notas honestas

- À janela mínima de aceite (640px), a fileira de 12 slots a 76px ocupava
  792px físicos (fator 0,78) e era cortada; no modo compacto ela agora
  encolhe para slot 60 / gap 4 (780px de layout → ~608px físicos) e cabe.
- A medição usa os trilhos, não as barras verdes (que esvaziam com casts
  dos bots) nem o texto (poluído pela linha de dicas do rodapé).
- A 1280px nada muda (âncora de teste exata: 76/8/1016).
- Originais descartáveis em `/tmp/opencode/cap091/` (fora do git).
