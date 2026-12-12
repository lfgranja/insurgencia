# Tasks — Bots locais determinísticos (077)

Base: `origin/dev` @ `4c22a02`. Assess `bots-locais` com `go` (R1);
spec/plan acima. R6 não executável (BF-007).

- [x] T001 `feature.json` → `specs/077-bots-locais`; branch `feature/077-bots-locais`.
- [x] T002 Lib: `comandos_bots` puro (pré-validação, 1×/líder) + campo `bots`/`texto_hud`.
- [x] T003 Testes unitários da policy (nível, posição exata, 1×, validação).
- [x] T004 Harness tick-a-tick até `Vitoria` <4000 ticks + hash reprodutível (2 runs).
- [x] T005 Binário: flag `--bots`, semeadura 4..=10, system `executar_bots`, coleta do rótulo.
- [x] T006 Capturas headless 720p sem-bots × com-bots em `docs/evidencias/ciclo-077-bots/`.
- [ ] T007 Roadmap/evidence/validate/release/converge + baseline; STATE 077.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T009 Pós-merge: PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
