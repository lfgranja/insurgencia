# Implementation Plan: toda a entrada na rede (122)

**Branch:** `122-entrada-total` | **Date:** 2026-12-21 | **Spec:** `specs/122-entrada-total/spec.md`

## Summary

`drenar_entrada` pura na lib do cliente (VecDeque → FilaComandos, preservando ordem) com teste; sistema `encaminhar_entrada` em `PostUpdate` que a chama quando conectado.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: bevy, sim, rede · **Testing**: `cargo nextest` · **Constraints**: determinismo · **Scale/Scope**: 1 função + 1 sistema

## Constitution Check

Sem regra nova. PASS.

## Design

```rust
pub fn drenar_entrada(pendentes: &mut VecDeque<Comando>, fila: &FilaComandos) -> usize
```
- `encaminhar_entrada(mut simulacao: ResMut<Simulacao>, fila: Res<FilaJogador>)` em `PostUpdate`.

## Project Structure

```text
crates/cliente/src/lib.rs      # funcao pura + teste
crates/cliente/src/main.rs     # sistema e agendamento
specs/122-entrada-total/
.specify/validations/entrada-total/
.specify/releases/entrada-total/
```
