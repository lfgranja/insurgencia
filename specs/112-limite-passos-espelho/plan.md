# Implementation Plan: limite de passos derivado (112)

**Branch**: `112-limite-passos-espelho` | **Date**: 2026-12-20 | **Spec**: `specs/112-limite-passos-espelho/spec.md`

## Summary

Substituir `limite_passos: 20_000` por um valor derivado de `ticks_alvo` e cobrir com a partida longa de coleta completa (1300 ticks, 4º ciclo), que falharia com o teto fixo.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 1300 ticks, 2 clientes

## Constitution Check

Sem regra nova. PASS.

## Design

- `limite_passos: 20_000_u64.saturating_add(u64::try_from(ticks_alvo).unwrap_or(0).saturating_mul(100))`.
- Teste `recarga_completa_permite_quarto_ciclo`: rota ao ponto, coleta em ~80 e em 1000; assert Materiais >= 20 e ponto com estado coerente.

## Project Structure

```text
crates/servidor/src/rede.rs     # limite derivado
crates/servidor/tests/rede.rs   # teste longo
specs/112-limite-passos-espelho/
.specify/validations/limite-passos-espelho/
.specify/releases/limite-passos-espelho/
```
