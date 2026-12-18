# Release R7 — monopolio-local

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-18

## Changelog

- Monopólio Local (Aliança Mercantil E): `monopolio_local` compra um ponto de coleta por 8 s (30 Ouro + 30 Fôlego, alcance 10 m, recarga 18 s); o time recebe 5 Ouro/s e só o conjurador coleta no ponto. Estado coberto pelo hash; recusas `MonopolioEmRecarga`/`MonopolioAtivo`. Funções/classes por jogador ainda não existem no protótipo (adaptação declarada).

## Rastreabilidade

- FR-097-1..6, T001–T009 (`specs/097-monopolio-local/tasks.md`).
- Assess com `go`: `.specify/assessments/monopolio-local/decision.md`. Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter os commits do ciclo: `monopolio_local` sai do registro, os campos do ponto/jogador e as recusas somem, e o hash volta ao formato anterior. Sem migração de dados.
