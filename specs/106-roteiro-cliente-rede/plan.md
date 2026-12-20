# Implementation Plan: roteiro no cliente de teste (106)

**Branch**: `106-roteiro-cliente-rede` | **Date**: 2026-12-20 | **Spec**: `specs/106-roteiro-cliente-rede/spec.md`

## Summary

Adicionar `PassoRoteiro` e `ClienteRede::novo_com_roteiro`; o roteiro substitui o mover padrão e envia cada passo no tick. Teste de aceite: 6 waypoints de ≤ 0,99 m até o ponto (validação de `LIMITE_MOVIMENTO_M = 1.0`), `coletar_ponto`, 210 ticks, Materiais ≥ 5 no coletor e 0 no outro.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Dependencies**: `insurgencia-sim`, `lightyear =0.31.0`, `bevy =0.20.1` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`) · **Constraints**: determinismo; sem `unwrap` em produção · **Scale/Scope**: 210 ticks, 2 clientes

## Constitution Check

Sem regra nova; reusa ações canônicas. PASS.

## Design

- `PassoRoteiro { pub tick: i64, pub acao: String, pub destino: Option<(f64, f64)> }`.
- `EstadoCliente { roteiro: Vec<PassoRoteiro>, roteiro_idx: usize }`; `passo_cliente` consome o próximo passo quando `mundo.tick >= tick`; o mover padrão só existe com roteiro vazio.
- `ClienteRede::novo_com_roteiro(servidor, ticks_alvo, roteiro)`.

## Project Structure

```text
crates/servidor/src/rede.rs     # roteiro
crates/servidor/tests/rede.rs   # teste de coleta legitima
specs/106-roteiro-cliente-rede/ # esta spec
.specify/validations/roteiro-cliente-rede/
.specify/releases/roteiro-cliente-rede/
```
