# Tasks — Mapa M legível + escala 800px + canal provado (074)

Base: `origin/dev` @ `aa4f929`. Fluxo de correção (bug): comportamento
preservado declarado na spec antes do fix. R6 não executável (BF-007).

- [ ] T001 Diagnóstico do mapa `M`: captura Xvfb do código atual (mesmo método das capturas do 072) + inspeção do spawn/sync dos nós; registrar causa-raiz (código vs venue) na evidence.
- [ ] T002 Fix do mapa `M` (fill/rótulos dos nós) com a menor mudança que preserve a semântica; teste manual por captura pareada mesma venue.
- [ ] T003 Clamps 800px: larguras fluidas (Percent com teto) em painel principal, minimapa, slots (largura de slot menor), feed e molduras; conferir por constantes + captura 800×600 e 1280×720.
- [ ] T004 Canalização: tentar comando legítimo com destino válido (fora do tile do jogador); capturar barra ativa ou demonstrar a recusa do sim com causa.
- [ ] T005 Capturas antes/depois em `docs/evidencias/ciclo-074-mapa/` (venue registrada; frames inválidos descartados e declarados).
- [ ] T006 Roadmap/evidence/validate/release/converge + baseline; nota STATE 074.
- [ ] T007 `./verify.sh` verde; ACR independente ≤2 rodadas; PR EN para `dev` com screenshots; tríade antes do merge.
- [ ] T008 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
