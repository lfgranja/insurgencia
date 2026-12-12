# Converge — 075-escala-800 (append-only)

## 2026-12-12 — 1ª entrada (escala responsiva)

- Fator puro `fator_escala_responsiva` (<900px → 0,78) + sistema
  `responsivo_escala`: ajusta `UiScale` e as translações Px de centragem
  do medidor (`-150×fator`) e do mapa de rotas (`-280×fator`) ao cruzar
  900px. Uma query duplicada de `&mut UiTransform` virou `ParamSet`
  (B0001 pego em captura, não em produção).
- Modo compacto <900px: feed oculto, slots elevados (bottom 210px),
  painel principal com teto de 58% de altura — a 800×600 nenhuma caixa
  primária se sobrepõe (captura headless); a 1280×720 layout do 074
  inalterado (fator 1.0, sistema inerte).
- Higiene: tasks do 074 marcadas como concluídas neste ciclo.
- Evidência headless sem janela (render target + `Screenshot::image`,
  método no README de evidências do ciclo) — o caminho Xvfb continua
  inviável pelo bug de present-mode sem DRI3.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/075-escala-800/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
