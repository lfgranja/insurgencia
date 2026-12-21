# Implementation Plan: dois jogadores na rede (123)

**Branch:** `123-dois-jogadores` | **Date:** 2026-12-21 | **Spec:** `specs/123-dois-jogadores/spec.md`

## Summary

Teste de 60 ticks com dois clientes de rota: A move para (0.5, 0), B para (0, 0.5); assertar posições finais exatas e convergentes.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 60 ticks, 2 clientes ativos

## Constitution Check

Sem regra nova. PASS.

## Design

- Teste `dois_jogadores_agem_na_rede` no crate `servidor`.
- Rotas com 1 passo cada (`mover` no tick 5) e semeadura nas duas pontas.

## Project Structure

```text
crates/servidor/tests/rede.rs   # teste (test-only)
specs/123-dois-jogadores/
.specify/validations/dois-jogadores/
.specify/releases/dois-jogadores/
```
