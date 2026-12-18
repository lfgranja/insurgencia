# Validate (R4) — modulo-runtime

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: as regras do Módulo são validadas (contrato + hash) mas não
executadas pelo motor; sem mudança de UI no cliente (declarado no PR).

## Conferência contra a spec (FR-095-1..4)

- FR-095-1: `ModuloExterno` tipado e `validar_modulo` com recusas por
  formato/campo/tipo `[EV]` (3 testes em `contratos/tests/manifesto.rs`).
- FR-095-2: ordem de recusa da `conferir_modulo` coberta (versão, regras
  ausentes, hash divergente, hash malformado antes das regras) `[EV]`.
- FR-095-3: `carregar_modulo` puro com closure; erro de leitura com o
  arquivo; hash divergente mapeado ao código estável
  `HASH_MODULO_DIVERGENTE` `[EV]` (2 testes no `sim`).
- FR-095-4: `--modulo modulos/exemplo` imprime o relatório estável e 1
  tick; diretório inválido e forma errada em exit 2 sem stdout `[EV]`
  (2 testes de CLI).

## Gates desta rodada

- `./verify.sh` na worktree: `ALL STAGES OK` (320/320 testes; check, clippy, nextest, fmt) `[EV]` 2026-12-18.
- 5 gates Python: todos PASS (sdd-completeness 91 specs/0 gaps; DAG 91/883/341/0; task-ids 0 dup; converge 70 baselined; hub-docs 0/0) `[EV]` 2026-12-18.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
