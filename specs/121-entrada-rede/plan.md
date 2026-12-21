# Implementation Plan: entrada na rede (121)

**Branch:** `121-entrada-rede` | **Date:** 2026-12-21 | **Spec:** `specs/121-entrada-rede/spec.md`

## Summary

`EspectadorCompartilhado::novo_com_fila`; no cliente, recursos `FilaJogador` e `UltimoEnvioMovimento`; `mover_jogador` enfileira `mover` a cada 0,5 m no modo conectado; teste no crate `rede` com a variante.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: bevy, sim, rede · **Testing**: `cargo nextest` + smoke · **Constraints**: determinismo · **Scale/Scope**: 1 variante, 2 recursos, 1 ramo

## Constitution Check

Sem regra nova. PASS.

## Design

- `EspectadorCompartilhado::novo_com_fila(servidor, ticks_alvo, fila)` constrói `ClienteRede::novo_com_fila` na thread.
- `FilaJogador(Option<FilaComandos>)` e `UltimoEnvioMovimento((f64, f64))`.
- `mover_jogador`: atualiza `local.intencao`; com fila, envia quando a distância ao último enviado ≥ 0,5 m e retorna sem `agendar_comando`.

## Project Structure

```text
crates/rede/src/espectador.rs  # variante com fila
crates/cliente/src/main.rs      # recursos e ramo
crates/servidor/tests/rede.rs   # teste da variante
specs/121-entrada-rede/
.specify/validations/entrada-rede/
.specify/releases/entrada-rede/
```
