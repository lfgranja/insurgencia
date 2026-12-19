# Release R7 — oficina-de-campo

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0`; nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-19

## Changelog

- Oficina de Campo (Artesão W): `oficina_de_campo` ergue uma banca de 45 s que vende os três itens tier 1 (`comprar_bandagem`, `comprar_alavanca`, `comprar_racao`) com Ouro e Materiais/Suprimentos do time; completa as 24 habilidades base.

## Rastreabilidade

- FR-102-1..10, T001–T008 (`specs/102-oficina-de-campo/tasks.md`).
- Assess com `go`: `.specify/assessments/oficina-de-campo/decision.md`. Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter os commits do ciclo: as ações e a estrutura somem e as contagens de teste voltam a 33/26. Sem migração de dados.

## Implementação (2026-12-19)

- `oficina_de_campo` + `comprar_bandagem`/`comprar_alavanca`/`comprar_racao`: banca de 45 s com raio de 5 m, preços do GDD §11.5 e efeitos (cura com cap, buff de dano a Nó, buff de regeneração). Completa as 24 habilidades base do GDD §10.
- Adaptações `[HIPÓTESE]`: sem inventário (compras repetidas renovam buffs); Alavanca incide no dano de `atacar_no`; Ração usa limiar efetivo 5/6.
