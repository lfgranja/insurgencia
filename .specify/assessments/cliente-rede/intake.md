# Intake: cliente conecta ao servidor (119)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 2)**: o cliente conecta (`--servidor`), espelha snapshots e renderiza.
- **Operador**: seguir a fatia jogável.
- **Captura (código atual)**: `crates/cliente` depende de `bevy` + `insurgencia-sim`; o loop local avança `Simulacao(Mundo)` num acumulador fixo; `insurgencia-rede` já tem `EspectadorCompartilhado` (118).

## Restate neutro

O cliente jogável não tem modo conectado: não aceita endereço de servidor nem substitui o mundo local pelo espelho autoritativo.

## NEEDS CLARIFICATION

Nenhuma.
