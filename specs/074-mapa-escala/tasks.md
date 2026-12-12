# Tasks — Mapa M legível + escala 800px + canal provado (074)

Base: `origin/dev` @ `aa4f929`. Fluxo de correção (bug): comportamento
preservado declarado na spec antes do fix. R6 não executável (BF-007).

- [x] T001 Diagnóstico do mapa `M`: captura Xvfb do código atual (mesmo método das capturas do 072) + inspeção do spawn/sync dos nós; registrar causa-raiz (código vs venue) na evidence.
- [x] T002 Fix do mapa `M` (fill/rótulos dos nós) com a menor mudança que preserve a semântica; teste manual por captura pareada mesma venue.
- [x] T003 Clamps 800px: larguras fluidas (Percent com teto) em painel principal, minimapa, slots (largura de slot menor), feed e molduras; conferir por constantes + captura 800×600 e 1280×720.
- [x] T004 Canalização: comando legítimo com destino = posição do jogador + nível/materiais dentro das guardas do sim; engajamento provado (log + texto `2/45`), conclusão em 45 ticks por construção do sim; barra mesh 3D `[NV]`.
- [x] T005 Capturas antes/depois em `docs/evidencias/ciclo-074-mapa/` (venue registrada; frames inválidos descartados e declarados).
- [x] T006 Roadmap/evidence/validate/release/converge + baseline; nota STATE 074.
- [x] T007 `./verify.sh` verde; ACR independente ≤2 rodadas; PR EN para `dev` com screenshots; tríade antes do merge.
- [x] T008 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
