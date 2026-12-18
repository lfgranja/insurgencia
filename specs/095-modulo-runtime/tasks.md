# Tasks — Módulos externos em runtime (095)

Base: `origin/dev` @ `2078c60`. Trabalho herdado de sessão anterior (posse
confirmada pelo SWE em 2026-12-18) e finalizado nesta. Assess
`modulo-runtime` com `Veredito: go` (R1); spec/plan acima. R6 não
executável (BF-007).

- [x] T001 `feature.json` → `specs/095-modulo-runtime`; branch `feature/095-modulo-runtime` (herdada).
- [x] T002 Contratos: `ModuloExterno` + `validar_modulo` + `conferir_modulo`.
- [x] T003 Núcleo: `ErroModulo` + `carregar_modulo` (closure de I/O) + `codigo_erro_modulo` + re-exports.
- [x] T004 Servidor: `--ticks N [--modulo DIR]` + relatório estável em stderr + exit 2 em erro.
- [x] T005 Testes: contratos (3), núcleo (2), servidor CLI (2) + clippy pedantic.
- [x] T006 Evidência: sem mudança de UI (declaração no PR); mídia visual de identidade.
- [x] T007 Roadmap/evidence/validate/release/converge + baseline; STATE 095.
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev`; tríade.
- [ ] T009 Pós-merge: promoção `dev → main` e escalonamento ao SWE; ledger fechado; limpeza com manifesto.
