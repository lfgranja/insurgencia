# Implementation Plan: aceite em duas partidas (124)

**Branch:** `124-aceite-duas-partidas` | **Date:** 2026-12-21 | **Spec:** `specs/124-aceite-duas-partidas/spec.md`

## Summary

Extrair `roteiro_vitoria()` e adicionar `aceite_duas_partidas_consecutivas` (`#[ignore]`): duas partidas de vitória, a segunda com cliente forjado, assertando vitória e ausência de divergência em ambas.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` · **Testing**: `cargo nextest` · **Constraints**: fora do gate padrão · **Scale/Scope**: ~270 s quando executado

## Constitution Check

Sem regra nova. PASS.

## Design

- `fn roteiro_vitoria() -> Vec<PassoRoteiro>` compartilhado pelo teste de vitória e pelo aceite.
- `#[test] #[ignore = "..."] fn aceite_duas_partidas_consecutivas()` com loop `[false, true]`.

## Project Structure

```text
crates/servidor/tests/rede.rs   # helper + teste ignorado
specs/124-aceite-duas-partidas/
.specify/validations/aceite-duas-partidas/
.specify/releases/aceite-duas-partidas/
```
