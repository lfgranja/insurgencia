# Implementation Plan: conexão no crate compartilhado (115)

**Branch**: `115-conexao-crate` | **Date**: 2026-12-20 | **Spec**: `specs/115-conexao-crate/spec.md`

## Summary

`git mv` de `rede.rs` para `insurgencia-rede`, reexport `pub use insurgencia_rede::{protocolo, rede};` no `servidor`, poda das dependências órfãs do `servidor` e `Cargo.lock` atualizado.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: `insurgencia-rede` ganha bevy/bevy_state/lightyear; `servidor` fica com sim + rede · **Testing**: `cargo nextest` · **Constraints**: `--locked` no gate · **Scale/Scope**: refatoração mecânica

## Constitution Check

Sem regra nova. PASS.

## Design

- `git mv crates/servidor/src/rede.rs crates/rede/src/rede.rs`; `insurgencia-rede` declara `pub mod rede;`.
- `servidor/src/lib.rs`: `pub use insurgencia_rede::{protocolo, rede};`.
- `servidor/Cargo.toml`: só `insurgencia-sim` e `insurgencia-rede`.

## Project Structure

```text
crates/rede/src/{lib,protocolo,rede}.rs
crates/servidor/            # reexport + CLI
specs/115-conexao-crate/
.specify/validations/conexao-crate/
.specify/releases/conexao-crate/
```
