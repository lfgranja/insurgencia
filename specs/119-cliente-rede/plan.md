# Implementation Plan: cliente conecta ao servidor (119)

**Branch:** `119-cliente-rede` | **Date:** 2026-12-20 | **Spec:** `specs/119-cliente-rede/spec.md`

## Summary

Adicionar `insurgencia-rede` ao cliente, a flag `--servidor`, o recurso `ModoRede`, o `EspectadorRede` (thread do 118) e o sistema `PreUpdate` `sincronizar_rede`, com o avanço local gateado.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: bevy, sim, rede · **Testing**: `cargo nextest` (lib do cliente) + smoke do binário · **Constraints**: determinismo; venue de captura [NV] · **Scale/Scope**: 1 flag, 1 sistema, 1 gate

## Constitution Check

Sem regra nova. PASS.

## Design

- `ModoRede(Option<SocketAddr>)` (default None) e `EspectadorRede(EspectadorCompartilhado)`.
- `argumento_servidor()` lê `--servidor <endereco>`.
- `sincronizar_rede` em `PreUpdate` substitui `Simulacao` quando `espelho.tick > simulacao.tick`.
- `avancar_simulacao` retorna cedo com `ModoRede(Some)`.
- Erro de conexão: `eprintln` e retorno limpo.

## Project Structure

```text
crates/cliente/src/main.rs     # flag, recursos, sistema, gate
crates/cliente/Cargo.toml      # dependencia insurgencia-rede
specs/119-cliente-rede/
.specify/validations/cliente-rede/
.specify/releases/cliente-rede/
```
