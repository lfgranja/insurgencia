# Implementation Plan: Aceite §16.4 — captura forjada recusada e ilha neutra (103)

**Branch**: `103-aceite-captura-forjada` | **Date**: 2026-12-20 | **Spec**: `specs/103-aceite-captura-forjada/spec.md`

## Summary

Estender o cliente de teste da fatia de rede para forjar uma **ação existente de
captura** (`sinalizar_alavanca`) fora de alcance e comprovar: recusa estável,
zero replicação e ilha neutra ao fim da partida. Toda a mecânica de recusa já
existe no `sim` (`CodigoRecusa::AlavancaForaDeAlcance`); o trabalho é de bancada
de teste e de superfície de leitura no servidor.

## Technical Context

**Language/Version**: Rust 2021, toolchain 1.99.1 (pin do ALVO)
**Primary Dependencies**: `insurgencia-sim` (regras), `lightyear =0.31.0` + `bevy =0.20.1` (rede), `thiserror =2.0.21`
**Storage**: N/A (estado em memória; determinístico)
**Testing**: `cargo nextest` (integração `crates/servidor/tests/rede.rs`, UDP loopback real)
**Target Platform**: Linux (CI ubuntu-latest)
**Project Type**: workspace Rust (crates)
**Performance Goals**: N/A (fatia de teste)
**Constraints**: determinismo obrigatório; sem relógio/rand no `sim`; sem `unwrap`/`expect` em produção
**Scale/Scope**: ~60 ticks por partida, 2 clientes

## Constitution Check

- Regras canônicas: o critério vem literalmente do GDD §16.4; nenhuma regra nova. PASS
- Determinismo: nenhuma mudança no `sim`; leitura de estado existente. PASS
- Evidência: teste de integração no gate do ALVO. PASS
- Fronteiras: sem promoção/merge em `main`, sem deploy. PASS

## Design

1. `crates/servidor/src/rede.rs`
   - `EstadoCliente.forjado: bool` → `forjado: Option<(String, Option<(f64, f64)>)>`.
   - `ClienteRede::novo(servidor, ticks, forjado: bool)` delega: `Some(("nao_existe", None))` ou `None`.
   - Novo `ClienteRede::novo_com_acao_forjada(servidor, ticks, acao, destino)`.
   - `passo_cliente`: envia a ação forjada uma vez (com `seq` próprio); a contagem de replicados compara a ação forjada com as ações replicadas.
   - `ServidorRede::ilhas_capturadas() -> Vec<u64>` lendo `Mundo.desafios_alavanca` (`capturada == true`).
2. `crates/servidor/tests/rede.rs`
   - Teste `captura_forjada_recusada_e_ilha_neutra`: servidor `novo(2, TICKS)`; cliente modificado `novo_com_acao_forjada(endereco, TICKS, "sinalizar_alavanca", None)` + cliente normal; roda; asserta SC-103-001..004.

## Project Structure

```text
crates/servidor/src/rede.rs        # forja parametrizável + leitura de ilhas
crates/servidor/tests/rede.rs      # novo teste de aceite
specs/103-aceite-captura-forjada/  # esta spec
.specify/validations/aceite-captura-forjada/
.specify/releases/aceite-captura-forjada/
```

## Phases

- Fase 1: código e teste (T001–T004)
- Fase 2: gate completo e convergência
- Fase 3: validação (R4) e release (R7)
