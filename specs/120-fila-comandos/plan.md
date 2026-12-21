# Implementation Plan: fila de comandos (120)

**Branch:** `120-fila-comandos` | **Date:** 2026-12-21 | **Spec:** `specs/120-fila-comandos/spec.md`

## Summary

`FilaComandos` (Arc<Mutex<VecDeque>>) no crate `rede`; campo `fila` no `EstadoCliente`; `novo_com_fila`; consumo de 1 comando por frame antes do mover padrão (desativado quando a fila existe); teste discriminante por posição final.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` · **Testing**: `cargo nextest` · **Constraints**: determinismo · **Scale/Scope**: 60 ticks

## Constitution Check

Sem regra nova. PASS.

## Design

```rust
#[derive(Clone, Default)]
pub struct FilaComandos { comandos: Arc<Mutex<VecDeque<(String, Option<(f64, f64)>)>>> }
impl FilaComandos {
    pub fn nova() -> Self;
    pub fn enviar(&self, acao: &str, destino: Option<(f64, f64)>);
    pub fn proximo(&self) -> Option<(String, Option<(f64, f64)>)>;
}
```
- `EstadoCliente.fila: Option<FilaComandos>`.
- `passo_cliente`: `let da_fila = estado.fila.as_ref().and_then(FilaComandos::proximo);` antes do `if`; ramo da fila depois do roteiro; mover padrão só com `roteiro.is_empty() && fila.is_none()`.

## Project Structure

```text
crates/rede/src/rede.rs         # FilaComandos + consumo
crates/servidor/tests/rede.rs   # teste
specs/120-fila-comandos/
.specify/validations/fila-comandos/
.specify/releases/fila-comandos/
```
