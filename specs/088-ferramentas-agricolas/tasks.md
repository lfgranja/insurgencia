# Tasks — Camponês W: Ferramentas Agrícolas (088)

Base: `origin/dev` @ `198ee8d`. Assess `ferramentas-agricolas` com
`Veredito: go` (R1); spec/plan acima. R6 não executável (BF-007).

- [x] T001 `feature.json` → `specs/088-ferramentas-agricolas`; branch `feature/088-ferramentas-agricolas`.
- [x] T002 Sim: constantes/token/nível/dispensa de destino/recusa + estado (`postura`, recargas, `lentidao` de PNJ) + hash.
- [x] T003 Sim: `aplicar_ferramentas_agricolas` + validação + sinal + decay; ganchos Enxada (jogador/PNJ) e cadência; Familiaridade no `mover`.
- [x] T004 Testes de integração no `sim` (postura/Enxada/Familiaridade/recusas/hash) + lib do cliente + contagens do servidor.
- [x] T005 Cliente: tecla O sem destino; 10º slot com rótulo de postura; fileira de 10; rótulo do feed.
- [x] T006 Capturas headless (9→10 slots, postura/sinal) × antes idêntico sem a ação; 640px medido como limitação.
- [x] T007 Roadmap/evidence/validate/release/converge + baseline; STATE 088.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T009 Pós-merge: comentário de promoção atualizada no PR `dev → main` aberto + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
