# Tasks — Repaginação de CI/CD (098)

Base: `origin/dev` `c0339c6`. Assess `ci-repaginacao` com `Veredito: go` (R1); spec/plan acima. R6 não executável (BF-007).

- [x] T001 Baseline registrada: p50 5,1 min/PR (40 runs verdes, 2026-12-18), ~5,2 runner-min.
- [x] T002 Job `changes` determinístico com classificação de domínios e shared⇒full.
- [x] T003 `rust-gate` condicional + `rust` agregador `if: always()` preservando o nome protegido.
- [x] T004 Cache por pool de confiança (restore em PR; save só em push; sem target) + `schedule` nightly.
- [x] T005 Provas locais: YAML válido + tabela de fixtures da classificação.
- [ ] T006 Canários remotos: docs-only (pulado/verde), vermelho plantado (agregador falha), shared = este PR.
- [x] T007 Converge/validate/release + mídia didática (outbox).
- [ ] T008 `./verify.sh` verde; ACR ≤2 rodadas; PR EN para `dev`; tríade.
- [ ] T009 Pós-merge: run completo em `dev`, PR `dev → main` escalado ao SWE; ledger fechado; limpeza com manifesto.
