# Implementation Plan: captura topo na rede (107)

**Branch**: `107-captura-topo-rede` | **Date**: 2026-12-20 | **Spec**: `specs/107-captura-topo-rede/spec.md`

## Summary

Teste de integração na fatia de rede: roteiro até A=(-1.5,-2.0), B=(0.0,-1.0), C=(1.5,-2.0) com `sinalizar_alavanca` após cada parada; assertar captura da ilha 1, progresso 3 e convergência. Sem mudança de produção.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as da fatia (sim, lightyear, bevy) · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 150 ticks, 2 clientes

## Constitution Check

Sem regra nova; usa ações canônicas e o roteiro existente. PASS.

## Design

- Helper `passo(tick, acao, destino)` no teste.
- Rota: 7 `mover` (≤ 0,9 m) e 3 `sinalizar_alavanca` (ticks 40/75/110).
- Asserções: `ilhas_capturadas()` contém 1; `progresso_alavancas()` contém `(1, 3)`; convergência dos dois clientes.

## Project Structure

```text
crates/servidor/tests/rede.rs   # teste novo (test-only)
specs/107-captura-topo-rede/
.specify/validations/captura-topo-rede/
.specify/releases/captura-topo-rede/
```
