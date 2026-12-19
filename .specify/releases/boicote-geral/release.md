# Release R7 — boicote-geral

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-19

## Changelog

- Boicote Geral (Aliança Mercantil R): `boicote_geral` abre, após 1,5 s de canalização, uma janela de 10 s (45 Fôlego, recarga 120 s, destino no Delta, nível 6) que suspende a renda de monopólios inimigos, fecha rotas inimigas e congela o ciclo de coleta de coletores inimigos, revelando o conjurador por 5 s. Estado coberto pelo hash.

## Rastreabilidade

- FR-101-1..8, T001–T008 (`specs/101-boicote-geral/tasks.md`).
- Assess com `go`: `.specify/assessments/boicote-geral/decision.md`. Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter os commits do ciclo: `boicote_geral` sai do registro, os campos do jogador/mundo e os guards somem, e as contagens de teste voltam a 32/25. Sem migração de dados.
