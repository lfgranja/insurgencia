# Tasks — Agitador E: Espalhar Rumores (084)

Base: `origin/dev` @ `c450406`. Assess `espalhar-rumores` com `go` (R1);
spec/plan acima. R6 não executável (BF-007).

- [x] T001 `feature.json` → `specs/084-espalhar-rumores`; branch `feature/084-espalhar-rumores`.
- [x] T002 Sim: constantes/token/nível/recusa + estado (`rumores_recarga_ticks`, `confuso_ticks`, `elite`) + hash.
- [x] T003 Sim: `aplicar_espalhar_rumores` + validação + decay + ramo confuso em `fase_ataque_pnjs`.
- [x] T004 Testes de integração no `sim` (área/elite/guarda de fase/hash) + regressões.
- [x] T005 Cliente: tecla Z + alvo no PNJ mais próximo; 7º slot e largura 596 na geometria.
- [x] T006 Capturas headless com `--bots` (cones confusos/estado) × antes idêntico sem a ação.
- [x] T007 Roadmap/evidence/validate/release/converge + baseline; STATE 084.
- [x] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev` com screenshots; tríade.
- [ ] T009 Pós-merge: novo PR de promoção `dev → main` + escalonamento ao SWE; ledger fechado; limpeza com manifesto.
