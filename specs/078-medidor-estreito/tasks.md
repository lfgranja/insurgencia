# Tasks — Medidor em janelas estreitas (078)

Base: `origin/dev` @ `0e100d1`. Correção direta com assess enxuto `go`;
comportamento preservado declarado na spec. R6 não executável (BF-007).

- [ ] T001 `feature.json` → `specs/078-medidor-estreito`; branch `feature/078-medidor-estreito`.
- [x] T002 Lib: `geometria_medidor_sincronia` + constantes + testes de fronteira.
- [x] T003 Sistema: aplicação contínua por largura (`Node.width` + translação); spawn sem teto 72%; trilho 100%.
- [x] T004 Capturas headless antes/depois 720×540 e 640×480 (sincronia) + regressões 800/720p.
- [ ] T005 Roadmap/evidence/validate/release/converge + baseline; STATE 078.
- [ ] T006 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T007 Pós-merge: promoção reusada via PR `dev → main` aberto + escalonamento atualizado ao SWE; ledger fechado; limpeza com manifesto.
