# Implementation Plan: crédito forjado no ponto de coleta (105)

**Branch**: `105-ponto-coleta-forjado` | **Date**: 2026-12-20 | **Spec**: `specs/105-ponto-coleta-forjado/spec.md`

## Summary

Expor `ServidorRede::materiais(peer)` e provar, na rede semeada, que a coleta forjada no ponto a partir do spawn é recusada (`DestinoInvalido`) e não credita Materiais em 120 ticks.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Primary Dependencies**: `insurgencia-sim`, `lightyear =0.31.0`, `bevy =0.20.1` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo; sem `unwrap`/`expect` em produção · **Scale/Scope**: 120 ticks, 2 clientes

## Constitution Check

Sem regra canônica nova; observa estado existente. PASS.

## Design

- `ServidorRede::materiais(&self, peer_id: u64) -> i64`: lê `Jogador.materiais` (0 quando o peer não existe).
- Teste `ponto_coleta_forjado_recusado_sem_credito` com `TICKS_ACEITE = 120`: servidor semeado; cliente forjado `coletar_ponto` com destino `(-4.0, 4.0)`; cliente normal; asserções de recusa, Materiais 0 e convergência.

## Project Structure

```text
crates/servidor/src/rede.rs     # accessor
crates/servidor/tests/rede.rs   # teste novo
specs/105-ponto-coleta-forjado/ # esta spec
.specify/validations/ponto-coleta-forjado/
.specify/releases/ponto-coleta-forjado/
```
