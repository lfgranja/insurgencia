# Release R7 — plano-mestre

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-17

## Changelog

- Intelectual R (Plano Mestre, GDD §10.2) implementado: canalização de
  3 s interrompível contra um Nó a ≤25 m (40 de Fôlego em duas metades,
  recarga 90 s, nível 6). No completion, o Nó acumula enfraquecimento
  (máx. 3) e o dano de PNJ cai 10% por acúmulo (maior valor entre os Nós;
  adaptação declarada, sem associação PNJ↔ilha). A revelação de layout do
  GDD não tem equivalente no protótipo (sem névoa) e é declarada fora de
  escopo. Cliente: tecla `5` + 15º slot `5 Plano` (fonte única
  `TOTAL_SLOTS_HUD`; compacto 48/4) + rótulo no feed.

## Rastreabilidade

- FR-094-1..5, T001–T009 (`specs/094-plano-mestre/tasks.md`).
- Assess com `go`: `.specify/assessments/plano-mestre/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist,
`plano_recarga_ticks`/`plano_ticks`/`plano_no_alvo` e `enfraquecimento`
somem do hash (goldens voltam), a canalização e a redução de PNJ somem e a
fileira volta a 14 slots/1184px. Sem migração de dados.
