# Validate (R4) — ci-repaginacao

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: canários docs-only e vermelho plantado dependem do workflow já em `dev` (executados em T009 e registrados no PR/ledger); nenhum nome de contexto, proteção ou secret é tocado.

## Conferência contra a spec (FR-098-1..7)

- FR-098-1: trigger sem `paths:` e com `schedule` `[EV]` (YAML parseado).
- FR-098-2: classificação com self-test de 18 casos e fixtures por pipe `[EV]` (docs-only `false`, shared `true`, desconhecido `true`).
- FR-098-3: agregador `rust` `if: always()` com `needs: [changes, rust-gate]` e decisão por results `[EV]` (YAML + inspeção).
- FR-098-4: job `gates` inalterado `[EV]` (diff).
- FR-098-5: restore/save separados, save só em `push`, sem `target/` `[EV]` (YAML).
- FR-098-6: canário shared = este PR `[EV]`; docs-only e vermelho plantado em T009 `[NV]`.
- FR-098-7: proteção/contextos/secrets intocados `[EV]` (nenhum comando os altera).

## Gates desta rodada

- `./verify.sh` na worktree: `ALL STAGES OK` (329/329 testes; check, clippy, nextest, fmt) `[EV]` 2026-12-18.
- 5 gates Python: todos PASS (sdd-completeness 93 specs/0 gaps; DAG 93/901/341/0; task-ids 0 dup; converge 72 baselined; hub-docs 0/0) `[EV]` 2026-12-18.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
