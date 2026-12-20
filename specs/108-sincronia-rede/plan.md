# Implementation Plan: sincronia na rede (108)

**Branch**: `108-sincronia-rede` | **Date**: 2026-12-20 | **Spec**: `specs/108-sincronia-rede/spec.md`

## Summary

Expor `ServidorRede::sincronias_iniciadas()` e escrever dois testes de rede: 3 peers sinalizam uma vez (inicia 1); 1 peer sinaliza duas vezes (não inicia).

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 60 ticks, 1 e 3 clientes

## Constitution Check

Sem regra nova; usa `sinalizar_sincronia` canônica. PASS.

## Design

- Accessor: `pub fn sincronias_iniciadas(&self) -> u64` lendo `Mundo.sincronias_iniciadas`.
- Testes: `sincronia_exige_peers_distintos` (3), `um_unico_peer_nao_inicia_sincronia` (1, duas sinalizações via roteiro em ticks 5 e 15).

## Project Structure

```text
crates/servidor/src/rede.rs     # accessor
crates/servidor/tests/rede.rs   # 2 testes
specs/108-sincronia-rede/
.specify/validations/sincronia-rede/
.specify/releases/sincronia-rede/
```
