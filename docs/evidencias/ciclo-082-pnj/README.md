# Ciclo 082 — screenshots antes/depois (PNJs extras dinâmicos)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`
e a câmera 3D **composta no mesmo render target** da UI (`Screenshot::image`);
`DISPLAY`/`WAYLAND_DISPLAY` removidos. Nenhuma janela aberta no display do
operador. “Antes” = binário do ciclo 081 (extras só no `sim`), “depois” =
binário deste ciclo; mesmo cenário de captura (`--bots`, debug aberto,
penalidade ativa, frame 120) — runs headless independentes podem divergir
em ticks de sim (delta de tempo real), como mostram os hashes do debug;
o delta provado é a presença dos cones extras (ambos com `PNJs: 8`). Os recortes são ampliações da região das
alavancas/centro derivadas dos frames integrais versionados.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-3d.png` | Frame integral pré-mudança: cena 3D + UI; guardas extras invisíveis (só `PNJs: 8` no debug e o evento no feed) | `c83e9f07b6a0d4c27de12e7cf88459497a74fcd7fd5eedf2c7a1031704007571` |
| `depois-3d.png` | Frame integral pós-mudança: cones extras visíveis junto às alavancas (bordas inferiores do feed/slots) | `6efe8b902beb4971d90b46a35344079caf13212508b20e2d2ad423f02f19015e` |
| `antes-recorte.png` | Recorte das alavancas/centro no antes: nenhum cone extra | `5c7cfd8060a68eb37378fc8b9746a34361e24b15c3f5e36866122be18d19ff61` |
| `depois-recorte.png` | Mesmo recorte no depois: cones avermelhados dos extras na borda inferior (parcialmente atrás do feed) | `87cc3c3c0862508ab31c573a995f3bbc1b2bb3825b66cc3c2b1bfe651be6e78d` |

## Notas honestas

- Os cones extras ficam junto às alavancas, região parcialmente coberta
  pelo feed/slots nesta câmera — a prova legível é o recorte; a prova
  estrutural é a decisão pura testada na lib + a contagem do debug (081).
- A composição 3D+UI no alvo é truque só da cópia descartável (não
  versionado); no app real a janela compõe as duas câmeras normalmente.
- Originais descartáveis em `~/.cache/cap074/out/hl082-*.png`.
