# Tasks — Escala responsiva 800px (075)

Base: `origin/dev` @ `c603a3b`. Correção direta; comportamento preservado
declarado na spec. R6 não executável (BF-007).

- [x] T001 `feature.json` → `specs/075-escala-800`; tasks do 074 marcadas.
- [x] T002 Lib: `fator_escala_responsiva` + testes de fronteira.
- [x] T003 Sistema `responsivo_escala` (`UiScale` + translações do medidor/mapa) registrado na cadeia.
- [x] T004 Aritmética 800px das caixas primárias com fator 0,78 registrada na evidence.
- [x] T005 Capturas headless 800×600 e 1280×720 em `docs/evidencias/ciclo-075-escala/`.
- [x] T006 Roadmap/evidence/validate/release/converge + baseline; STATE 075.
- [ ] T007 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T008 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
