# Tasks — Geometria vertical em janelas baixas (079)

Base: `origin/dev` @ `96ecf7d`. Correção direta com assess enxuto `go`;
comportamento preservado declarado na spec. R6 não executável (BF-007).

- [ ] T001 `feature.json` → `specs/079-vertical-baixa`; branch `feature/079-vertical-baixa`.
- [x] T002 Lib: `geometria_vertical_janela` + constantes + testes (regressões + faixa H<600).
- [x] T003 Sistema: `RaizMinimapa`, leitura de altura, aplicação contínua (minimapa/slots/painel).
- [x] T004 Capturas headless antes/depois 720×540 e 640×480 (sincronia) + regressões 800/720p.
- [x] T005 Roadmap/evidence/validate/release/converge + baseline; STATE 079.
- [ ] T006 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T007 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
