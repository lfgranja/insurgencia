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

## Errata registrada pela ACR rodada 1 (2026-12-12, append-only)

- Onde a 1ª entrada diz “translações Px de centragem com fator”, leia-se:
  as translações ficam **constantes** — `Val::Px` já é multiplicado pelo
  `UiScale` na resolução (`bevy_ui`), então multiplicar pelo fator as
  escalaria duas vezes (medidor/mapa descentrados a <900px). No compacto
  o medidor é deslocado para a direita do painel (`-60px` → borda em
  353px a 800px, painel termina em 346px).
- O painel principal ganhou `Overflow::Hidden`: com teto de altura, o
  texto não vaza mais para fora do fundo no compacto (a dica completa
  continua no debug).
