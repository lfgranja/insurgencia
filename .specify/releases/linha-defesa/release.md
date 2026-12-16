# Release R7 — linha-defesa

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-16

## Changelog

- Guerreiro R (Linha de Defesa, GDD §10.6) implementado: ergue uma linha
  de 8 s (45 de Fôlego + 15 Materiais, recarga 105 s, nível 6) que
  interdita a travessia (`mover` cruzando recusa `CaminhoBloqueado`) e
  concede 20% de resistência a aliados do lado protegido a ≤8 m. Cliente:
  tecla `2` + 12º slot `2 Linha` (fileira 1016px) + marcador fino da
  linha no mundo + rótulo no feed.

## Rastreabilidade

- FR-090-1..6, T001–T009 (`specs/090-linha-defesa/tasks.md`).
- Assess com `go`: `.specify/assessments/linha-defesa/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, `linhas_defesa`
somem do hash (goldens voltam), o bloqueio e a resistência somem da
validação de `mover` e da rota de dano, e a fileira volta a 11
slots/932px. Sem migração de dados.
