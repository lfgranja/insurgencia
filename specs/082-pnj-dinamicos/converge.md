# Converge — 082-pnj-dinamicos (append-only)

## 2026-12-12 — 1ª entrada (PNJs extras dinâmicos)

- Decisão pura `marcadores_pnj_a_sincronizar(presentes, ativos)` na lib
  do cliente (diferenças ordenadas de `BTreeSet`) + quarto mapa `pnjs`
  em `MarcadoresDinamicos`: o reconciliador spawna a malha cônica dos
  PNJs estáticos para cada id dinâmico ativo fora do conjunto de boot
  (1–4) e despawna os inativos/ausentes — molde de barreiras/pontes.
- Fecha a superfície incompleta do ciclo 081: os guardas extras da
  penalidade (101–104) passam de entidades invisíveis só no `sim`/debug
  a cones visíveis junto às alavancas, com o sync estático cuidando de
  pose/visibilidade por frame via `MarcadorPnj(id)`.
- `sim`/`servidor`/`contratos` intocados; nenhuma dependência nova.
- Prova: testes da decisão pura + capturas headless sem janela com a
  câmera 3D composta no render target da cópia descartável (antes:
  extras invisíveis com `PNJs: 8` no debug; depois: cones junto às
  alavancas, recortes versionados).
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/082-pnj-dinamicos/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
