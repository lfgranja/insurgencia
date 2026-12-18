# Tasks — Monopólio Local (097)

Base: `origin/dev` `6b15e03`. Assess `monopolio-local` com `Veredito: go` (R1); spec/plan acima. R6 não executável (BF-007).

- [x] T001 Constantes + `monopolio_local` no registro, nível 3 e bloqueio por silêncio.
- [x] T002 Estado: campos em `PontoDeColeta`/`Jogador` + inicialização + `CodigoRecusa`.
- [x] T003 Lógica: `aplicar_monopolio`, `avancar_monopolios`, restrição de coleta.
- [x] T004 Validação: `validar_monopolio` + dispatch em `ValidacaoComandos::validar`.
- [x] T005 Hash: campos do ponto e recarga do jogador.
- [x] T006 Testes: 6 cenários no `crates/sim/tests/simulacao.rs`.
- [x] T007 Artefatos: analyze/converge/validate/release + mídia didática.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev`; tríade.
- [ ] T009 Pós-merge: reconciliação `main→dev` se a promoção avançar; PR `dev → main` escalado ao SWE; ledger fechado; limpeza com manifesto.
