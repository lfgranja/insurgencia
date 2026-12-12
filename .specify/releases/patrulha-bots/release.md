# Release R7 — patrulha-bots

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Patrulha determinística dos bots não-líderes (7–10) do modo `--bots`:
  ramo estrito da policy pura emite `mover` stateless rumo a cantos
  distantes (±120,±90m, ciclo por tick), passo de 0,9m pré-validado —
  os bots se deslocam pela arena em vez de ficarem parados nos spawns.
- Marcadores 7–10 coloridos no minimapa persistente, visíveis apenas com
  peers presentes (sem `--bots`, somem sozinhos).
- Líderes, vitória do harness do 077 e o comportamento sem a flag
  permanecem intactos (captura sem flag byte-idêntica à do 075).

## Rastreabilidade

- FR-080-1..4, T001–T008 (`specs/080-patrulha-bots/tasks.md`).
- Assess com `go`: `.specify/assessments/patrulha-bots/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Sem `--bots`,
nenhum comportamento novo permanece observável.
