# Implementation Plan: recarga do ponto na rede (110)

**Branch**: `110-recarga-ponto-rede` | **Date**: 2026-12-20 | **Spec**: `specs/110-recarga-ponto-rede/spec.md`

## Summary

Teste de 1200 ticks: rota ao ponto, coleta em ~80, segundo `coletar_ponto` em 1000, `materiais >= 20` no fim. Test-only.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 1200 ticks, 2 clientes

## Constitution Check

Sem regra nova. PASS.

## Design

- Reusa waypoints e roteiro (106).
- `TICKS_RECARGA = 1200`; assert `>= 20` (4 ciclos) - prova a recarga.

## Project Structure

```text
crates/servidor/tests/rede.rs   # teste (test-only)
specs/110-recarga-ponto-rede/
.specify/validations/recarga-ponto-rede/
.specify/releases/recarga-ponto-rede/
```
