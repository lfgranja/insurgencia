# Implementation Plan: esgotamento e recusa na recarga (110)

**Branch**: `110-recarga-ponto-rede` | **Date**: 2026-12-20 | **Spec**: `specs/110-recarga-ponto-rede/spec.md`

## Summary

Teste de rede de 520 ticks: rota até o ponto, coleta contínua (3 ciclos = 15) e nova tentativa após o esgotamento; assertar estoque 0, recarga > 0, nenhum crédito extra e nenhuma divergência. Accessor `ponto_coleta(id)`.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 520 ticks, 2 clientes

## Constitution Check

Sem regra nova. PASS.

## Design

- `ServidorRede::ponto_coleta(&self, id: u64) -> Option<(u8, i64)>` lendo `Mundo.pontos_coleta`.
- Teste `ponto_esgota_e_recusa_durante_recarga`: rota (6 waypoints), coleta em ~80 e tentativa em 450.

## Project Structure

```text
crates/servidor/src/rede.rs     # accessor
crates/servidor/tests/rede.rs   # teste
specs/110-recarga-ponto-rede/
.specify/validations/recarga-ponto-rede/
.specify/releases/recarga-ponto-rede/
```
