# Implementation Plan: crate de rede compartilhado (114)

**Branch**: `114-rede-crate` | **Date**: 2026-12-20 | **Spec**: `specs/114-rede-crate/spec.md`

## Summary

Criar `crates/rede` (`insurgencia-rede`) com `protocolo` movido de `servidor`, dependência + reexport no `servidor`, `Cargo.lock` atualizado.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: sim, serde, serde_json, sha2, thiserror · **Testing**: `cargo nextest` · **Constraints**: `--locked` no gate · **Scale/Scope**: refatoração mecânica

## Constitution Check

Sem regra nova. PASS.

## Design

- `crates/rede/{Cargo.toml,src/{lib.rs,protocolo.rs}}`.
- `servidor/src/lib.rs`: `pub use insurgencia_rede::protocolo;`.
- `servidor/Cargo.toml`: `insurgencia-rede = { path = "../rede" }`.

## Project Structure

```text
crates/rede/                   # novo crate
crates/servidor/               # reexport
specs/114-rede-crate/
.specify/validations/rede-crate/
.specify/releases/rede-crate/
```
