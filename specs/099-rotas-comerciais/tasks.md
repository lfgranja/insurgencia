# Tasks — Rotas Comerciais (099)

- [x] T001 Constantes + `rotas_comerciais` no registro, nível 2 e bloqueio por silêncio (`crates/sim/src/lib.rs`).
- [x] T002 Estado: `Rota`, campos de `Jogador`/`Mundo`, inicialização e `CodigoRecusa`.
- [x] T003 Lógica: `iniciar_rota`, `avancar_rotas`, expiração e crédito de Ouro no `mover`.
- [x] T004 Validação: guardas no `iniciar_rota` + dispatch em `ValidacaoComandos::validar`.
- [x] T005 Hash: campos do jogador e coleção de rotas.
- [x] T006 Testes: 14 cenários em `crates/sim/tests/simulacao.rs`.
- [x] T007 Artefatos: analyze/converge/validate/release + mídia didática do PR.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev`; tríade. (CI e ACR-1 verdes; correções da ACR no head seguinte)
- [ ] T009 Pós-merge: reconciliação `main→dev` se a promoção avançar; PR `dev → main` escalado ao SWE; ledger fechado; limpeza com manifesto.
