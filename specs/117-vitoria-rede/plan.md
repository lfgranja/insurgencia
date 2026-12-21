# Implementation Plan: vitória na rede (117)

**Branch**: `117-vitoria-rede` | **Date**: 2026-12-20 | **Spec**: `specs/117-vitoria-rede/spec.md`

## Summary

Accessor `vitoria()` e teste de 3900 ticks: nível 3, canal nos Nós 1, 2 e 3 com movers de 0,5 m entre eles; assertar vitória, Resistência 0 e ausência de divergência.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 3900 ticks, 2 clientes

## Constitution Check

Sem regra nova. PASS.

## Design

- `ServidorRede::vitoria(&self) -> bool` via `matches!(resultado, Some(ResultadoPartida::Vitoria))`.
- Roteiro: 5 mover(0.5,0) · 1810 propaganda · 2450/2460 mover · 2500 propaganda · 3140/3150 mover · 3190 propaganda.

## Project Structure

```text
crates/rede/src/rede.rs          # accessor
crates/servidor/tests/rede.rs    # teste
specs/117-vitoria-rede/
.specify/validations/vitoria-rede/
.specify/releases/vitoria-rede/
```
