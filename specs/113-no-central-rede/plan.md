# Implementation Plan: conversão de Nó na rede (113)

**Branch**: `113-no-central-rede` | **Date**: 2026-12-20 | **Spec**: `specs/113-no-central-rede/spec.md`

## Summary

Accessores `resistencia_ideologica`/`nos_estado` e teste de 2600 ticks: mover ao Nó 1, esperar o nível 3, `propaganda_no`, permanecer; assertar Resistência 70, Nó 1 convertido e sem divergência.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 2600 ticks, 2 clientes

## Constitution Check

Sem regra nova. PASS.

## Design

- `ServidorRede::resistencia_ideologica(&self) -> i64`.
- `ServidorRede::nos_estado(&self) -> Vec<(u64, i64, bool)>`.
- Roteiro: `mover (0.5,0)` em 5; `propaganda_no (0.5,0)` em 1810.

## Project Structure

```text
crates/servidor/src/rede.rs     # accessores
crates/servidor/tests/rede.rs   # teste
specs/113-no-central-rede/
.specify/validations/no-central-rede/
.specify/releases/no-central-rede/
```
