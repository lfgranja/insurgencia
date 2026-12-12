# Analyze — HUD consolidada dos gêneros (assess) [read-only]

Revisão cruzada intake/research/problem/concept × GDD §12 × código em
`origin/dev` @ `cd7d06d` × assess anterior (`hud-base-sem-debug`, itens
DEFER 6–8). Escrita somente em `.specify/assessments/hud-consolidada-generos/`.

## Consistência

- O decide ativa exatamente os DEFER 6 (minimapa), 7 (frames/feed, escopo
  espelho) e o núcleo do 8 (piso de escala/contraste), sem contradizer o
  assess 072 — que os adiou por appetite/ausência de prova, não por veto.
- NC-1/2/3 têm destino único no `research.md`; nenhuma NC some entre
  estágios. NC-2 vira fronteira de escopo (espelho rotulado), não pergunta.
- Trava do `go` conferida no `decision.md` (problem/evidence `strong`,
  `Recommended option: B ≠ none`); divergência DEFER/REJECT justificada em
  1 linha, conforme o prompt do ciclo.

## Riscos carregados ao specify

- **R6 não executável (BF-007)**: registrar, nunca simular issue/`gh`.
- Captura de estados interativos sob Xvfb esbarra no bug de present-mode
  (Bevy 0.20.1 sem DRI3): o specify deve exigir readback headless
  reproduzível do head do PR ou marcar `[NV]` por estado — nunca mock.
- Custo por frame agregado das superfícies novas e escala ≤800px: medir/
  provar por captura na primeira fatia, não presumir.
- Clutter a 1280×720: minimapa/feed/slots só cabem **deslocando** o painel
  de texto (dica curta, bloco Estado enxuto), nunca somando sobre ele.

## Veredito do analyze

Sem inconsistência bloqueante. O specify pode fatiar pela ordem de
dependência: integridade/contraste (P0) → captura headless → minimapa →
vitória/feed → slots/frames, cada fatia ≤ teto revisável com evidência
própria.
