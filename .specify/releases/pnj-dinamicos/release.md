# Release R7 — pnj-dinamicos

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Guardas extras da penalidade ×2 (101–104) ganham malhas 3D no cliente:
  reconciliador dinâmico por id (decisão pura testada na lib) spawna o
  cone dos PNJs estáticos quando o guarda está ativo no espelho e o
  despawna na inativação — o jogador finalmente vê quem o está atacando.
- Fecha a superfície incompleta do ciclo 081 sem tocar o `sim`.

## Rastreabilidade

- FR-082-1..4, T001–T007 (`specs/082-pnj-dinamicos/tasks.md`).
- Assess com `go`: `.specify/assessments/pnj-dinamicos/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; os extras voltam a existir só no `sim`
(como no 081), sem migração de dados.
