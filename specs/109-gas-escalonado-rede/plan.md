# Implementation Plan: gás escalonado na rede (109)

**Branch**: `109-gas-escalonado-rede` | **Date**: 2026-12-20 | **Spec**: `specs/109-gas-escalonado-rede/spec.md`

## Summary

Expor `ServidorRede::vida(peer)` e provar na rede: 2 sinalizações cedo, janela expira, terceira sinalização aplica gás; sem captura e com convergência.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 320 ticks, 3 clientes

## Constitution Check

Sem regra nova; usa `sinalizar_sincronia` canônica. PASS.

## Design

- Accessor: `pub fn vida(&self, peer_id: u64) -> i64` (0 se ausente).
- Teste `entrada_pingada_aplica_gas_na_rede`: roteiros em ticks 5 / 10 / 200.

## Project Structure

```text
crates/servidor/src/rede.rs     # accessor
crates/servidor/tests/rede.rs   # teste
specs/109-gas-escalonado-rede/
.specify/validations/gas-escalonado-rede/
.specify/releases/gas-escalonado-rede/
```
