# Implementation Plan: mundo-semente na rede (104)

**Branch**: `104-mundo-semeado-rede` | **Date**: 2026-12-20 | **Spec**: `specs/104-mundo-semeado-rede/spec.md`

## Summary

Adicionar semeadura opt-in (`semear()`) ao `ServidorRede` e ao `ClienteRede`, usando `sim::semear_espelho_local`, e expor o progresso das alavancas para o teste de captura forjada sobre ilha real. Sem protocolo novo.

## Technical Context

**Language/Version**: Rust 2021, 1.99.1 · **Primary Dependencies**: `insurgencia-sim`, `lightyear =0.31.0`, `bevy =0.20.1` · **Testing**: `cargo nextest` (`crates/servidor/tests/rede.rs`, UDP loopback) · **Constraints**: determinismo; sem `unwrap`/`expect` em produção · **Scale/Scope**: 60 ticks, 2 clientes

## Constitution Check

Nenhuma regra canônica nova; a semeadura usa função de protótipo já documentada (`[HIPÓTESE]`, não cânone). Determinismo preservado (BTreeMap). Sem promoção/deploy. PASS.

## Design

- `ServidorRede::semear(&mut self)` e `ClienteRede::semear(&mut self)`: chamam `semear_espelho_local` no `Mundo` do respectivo estado; seguros antes do primeiro `passo()` (nenhum update Bevy rodou).
- `ServidorRede::progresso_alavancas(&self) -> Vec<(u64, usize)>`: `(ilha_id, progresso)` ordenado por `BTreeMap`.
- Teste `mundo_semeado_captura_forjada_nao_avanca`: servidor semeado; cliente forjado (`sinalizar_alavanca`) e cliente normal, ambos semeados; asserções de convergência, progresso 0 e nenhuma ilha capturada.

## Project Structure

```text
crates/servidor/src/rede.rs        # semear, progresso_alavancas
crates/servidor/tests/rede.rs      # teste novo
specs/104-mundo-semeado-rede/      # esta spec
.specify/validations/mundo-semeado-rede/
.specify/releases/mundo-semeado-rede/
```
