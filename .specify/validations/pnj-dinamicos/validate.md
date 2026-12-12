# Validate (R4) — pnj-dinamicos

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-082-1..4)

- FR-082-1: `marcadores_pnj_a_sincronizar` puro (diferenças ordenadas de
  conjuntos) com testes verdes `[EV]`.
- FR-082-2: quarto mapa `pnjs` no reconciliador dinâmico; spawn com a
  malha cônica dos estáticos via `spawnear_marcador` + `MarcadorPnj(id)`;
  despawn como barreiras/pontes/armadilhas `[EV]`.
- FR-082-3: malha presente ⟺ PNJ dinâmico ativo — aparece com a
  penalidade (081) e some na inativação `[EV]` (capturas + decisão pura).
- FR-082-4: captura 3D+UI headless antes/depois com cones extras junto às
  alavancas no depois (recortes versionados) `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Os cones extras ficam parcialmente atrás do feed/slots nesta câmera —
   a prova legível são os recortes; pose por frame é do sync estático.
2. PNJs de boot (1–4) seguem estáticos por construção (conjunto excluído
   da decisão dinâmica); se um dia o boot mudar, o filtro deve acompanhar.
3. A composição 3D+UI é truque da cópia de captura (não versionado); em
   GUI real a composição é a normal do Bevy. R6 não executável (BF-007).
