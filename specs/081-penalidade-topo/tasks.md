# Tasks — Penalidade de grupo ×2 da Ilha do Topo (081)

Base: `origin/dev` @ `70df576`. Assess `penalidade-topo` com `go` (R1);
spec/plan acima. R6 não executável (BF-007).

- [ ] T001 `feature.json` → `specs/081-penalidade-topo`; branch `feature/081-penalidade-topo`.
- [x] T002 Sim: latch `penalidade_ativa` + ativação/desativação em `avancar_desafios_alavanca` + hash.
- [x] T003 Testes de integração no `sim` (solo/grupo/equipe/latch/captura) + rótulo no cliente.
- [x] T004 Capturas headless com debug aberto: `--bots` PNJs 8 × antes/sem flag 4.
- [x] T005 Roadmap/evidence/validate/release/converge + baseline; STATE 081.
- [ ] T006 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T007 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
