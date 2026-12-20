# Intake: crate de rede compartilhado (114)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 1)**: extrair a camada de rede compartilhada para um crate próprio, com o gate do `servidor` verde (condição C1).
- **Operador**: começar a fatia jogável em rede pela fase 1.
- **Captura (código atual)**: `protocolo.rs` (285 linhas, serde/serde_json/sha2/thiserror/sim) mora em `crates/servidor/src/`; `rede.rs` importa `crate::protocolo`; testes de `servidor` importam `insurgencia_servidor::protocolo`.

## Restate neutro

O protocolo de rede está acoplado ao crate do servidor de teste; para o cliente jogável consumi-lo (fases 2–3), ele precisa de um lar compartilhado, sem quebrar o gate atual.

## NEEDS CLARIFICATION

Nenhuma.
