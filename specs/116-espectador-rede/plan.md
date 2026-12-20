# Implementation Plan: espectador na rede (116)

**Branch**: `116-espectador-rede` | **Date**: 2026-12-20 | **Spec**: `specs/116-espectador-rede/spec.md`

## Summary

`EstadoCliente.sem_comandos` suprime o envio; `ClienteRede::novo_espectador` e `mundo()`; teste de 60 ticks com 1 peer provando convergência e 0 comandos.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: as do crate `rede` · **Testing**: `cargo nextest` (`crates/rede/tests/rede.rs`? não: os testes de rede estão em `crates/servidor/tests/rede.rs`) · **Constraints**: determinismo · **Scale/Scope**: 60 ticks, 1 cliente

## Constitution Check

Sem regra nova. PASS.

## Design

- `sem_comandos: bool` (default false) no `EstadoCliente`; ramo no `passo_cliente`.
- `pub fn novo_espectador(servidor, ticks_alvo) -> Result<Self, ErroRede>`; `pub fn mundo(&self) -> &Mundo`.
- Teste `espectador_espelha_sem_enviar_comandos` em `crates/servidor/tests/rede.rs` (o crate `servidor` reexporta `rede` e os testes de integração vivem lá).

## Project Structure

```text
crates/rede/src/rede.rs          # sem_comandos, novo_espectador, mundo()
crates/servidor/tests/rede.rs    # teste
specs/116-espectador-rede/
.specify/validations/espectador-rede/
.specify/releases/espectador-rede/
```
