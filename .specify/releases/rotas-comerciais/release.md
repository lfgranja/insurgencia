# Release R7 — rotas-comerciais

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-18

## Changelog

- Rotas Comerciais (Aliança Mercantil W): `rotas_comerciais` abre, após 2 s de canalização, uma passagem de 20 s entre a posição do conjurador e o destino (≤12 m); cada travessia aliada rende 10 de Ouro ao time, até 8 por rota. Custo 35 Fôlego, recarga 25 s; dano ou movimento cancelam sem devolver o custo. Estado coberto pelo hash.

## Rastreabilidade

- FR-099-1..8, T001–T009 (`specs/099-rotas-comerciais/tasks.md`).
- Assess com `go`: `.specify/assessments/rotas-comerciais/decision.md`. Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter os commits do ciclo: `rotas_comerciais` sai do registro, `Rota`/campos do jogador e a serialização do hash somem, e as contagens de teste voltam a 31/24. Sem migração de dados.
