# Tasks — Patrulha dos bots locais (080)

Base: `origin/dev` @ `9038dc0`. Assess `patrulha-bots` com `go` (R1);
spec/plan acima. R6 não executável (BF-007).

- [ ] T001 `feature.json` → `specs/080-patrulha-bots`; branch `feature/080-patrulha-bots`.
- [x] T002 Lib: ramo de patrulha `peer>=7` em `comandos_bots` + `destino_patrulha` puro.
- [x] T003 Testes: guardas da patrulha, lote sem vazamento p/ líderes, contenção no quadrado; harness 077 verde.
- [x] T004 Minimapa: marcadores 7–10 (spawn + sync), ocultos sem a flag.
- [x] T005 Capturas headless `--bots` frame 240 (com marcadores em movimento) × sem flag.
- [ ] T006 Roadmap/evidence/validate/release/converge + baseline; STATE 080.
- [ ] T007 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T008 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
