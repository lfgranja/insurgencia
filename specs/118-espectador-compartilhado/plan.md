# Implementation Plan: espectador compartilhado (118)

**Branch**: `118-espectador-compartilhado` | **Date**: 2026-12-20 | **Spec**: `specs/118-espectador-compartilhado/spec.md`

## Summary

Derive `Clone` em `Mundo`; módulo `espectador` em `insurgencia-rede` com thread, canal de erro e `Mutex<Mundo>`; teste de loopback lendo o espelho.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` + `sim` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 60 ticks

## Constitution Check

Sem regra nova; derive aditivo. PASS.

## Design

- `crates/sim`: `#[derive(Debug, Clone)] pub struct Mundo`.
- `crates/rede/src/espectador.rs`: `EspectadorCompartilhado { mundo: Arc<Mutex<Mundo>>, encerrar, handle }`.
- Teste `espectador_compartilhado_espelha_em_thread` em `crates/servidor/tests/rede.rs`.

## Project Structure

```text
crates/sim/src/lib.rs            # derive Clone
crates/rede/src/{lib,espectador}.rs
crates/servidor/tests/rede.rs
specs/118-espectador-compartilhado/
.specify/validations/espectador-compartilhado/
.specify/releases/espectador-compartilhado/
```
