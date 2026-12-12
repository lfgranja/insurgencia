# Validate (R4) — mapa-escala

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR; as
ressalvas estão documentadas, não escondidas.

## Conferência contra a spec (FR-074-1..4)

- FR-074-1 (mapa `M` legível): causa-raiz isolada por bisect (visibilidade
  herdada de filhos nascidos sob raiz `Hidden` não se recuperava ao abrir);
  fix alterna nós/arestas/segmentos/anel junto com a raiz no
  `alternar_paineis`; captura headless mostra fill por controle, rótulos
  legíveis, arestas e anel dourado `[EV]`.
- FR-074-2/800px: clamps aplicados (painel `px(430)`/`max 55%`, minimapa
  `max 30%`, slots 76px); a 1280×720 o layout permanece sem colisões
  (capturas do 073 + inicial do 074); a 800×600 persistem sobreposições —
  limitação conhecida registrada, fora do aceite `[EV]` captura.
- FR-074-3 (canalização provada ou causa demonstrada): três tentativas
  legítimas registradas — recusa por nível (`AcaoBloqueada`, log do
  cenário) e, com nível liberado, destino fora de tile válido não inicia
  construção (sem recusa, `construcao_ponto=None`). Barra sobre o avatar
  segue `[NV]` visual com causa demonstrada.
- FR-074-4 (evidência reproduzível): capturas headless sem janela
  (render target + `Screenshot::image`), método descrito no README de
  evidências; frames inválidos descartados e declarados `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Mapa `M` corrigido só foi provado em captura headless da cópia
   descartável com o mesmo código do PR (wedge de toggle exercitado via
   preset de cenário espelhando o `alternar_paineis` real).
2. 800×600 com sobreposições — aceite é 1280×720.
3. Custo ms/frame `[NV]` sem profiling.
4. R6 não executável (BF-007), registrado no `analyze.md`.
