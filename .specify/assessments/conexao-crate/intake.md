# Intake: conexão no crate compartilhado (115)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 1)**: extrair a camada de rede compartilhada (protocolo + conexão cliente/servidor) e migrar o `servidor`, com o gate verde (C1).
- **Operador**: continuar a fase 1.
- **Captura (código atual)**: `rede.rs` (~1300 linhas; Bevy + Lightyear + sim + protocolo) mora em `crates/servidor/src/`; `servidor` mantém bevy/lightyear/serde/sha2/thiserror para servi-lo; exemplos e testes usam `insurgencia_servidor::rede`.

## Restate neutro

A conexão autoritativa ainda pertence ao crate do servidor de teste; o cliente jogável não a alcança sem depender dele. Falta movê-la para `insurgencia-rede`.

## NEEDS CLARIFICATION

Nenhuma.
