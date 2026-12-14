# Tasks — Guerreiro E: Carga de Piquete (087)

Base: `origin/dev` @ `d96d17d`. Assess `carga-piquete` com `go` (R1);
spec/plan acima. R6 não executável (BF-007).

- [x] T001 `feature.json` → `specs/087-carga-piquete`; branch `feature/087-carga-piquete`.
- [x] T002 Sim: constantes/token/nível/silêncio/recusa + estado (`carga_recarga`, `lentidao`) + hash.
- [x] T003 Sim: `aplicar_carga_piquete` + validação + sinal + decay; lentidão ×0,85 no `mover`.
- [x] T004 Testes de integração no `sim` (corredor/lentidão/recusas/hash) + lib do cliente + regressões do servidor.
- [x] T005 Cliente: tecla X + destino por direção pressionada; slot de recarga; rótulo do feed.
- [x] T006 Capturas headless (slot/evento) × antes idêntico sem a ação.
- [x] T007 Roadmap/evidence/validate/release/converge + baseline; STATE 087.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T009 Pós-merge: promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
