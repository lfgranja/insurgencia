# Intake: aceite de captura forjada (103)

**Desvios:** nenhum (fonte: GDD §16.4 + spec 100).

## Vozes

- **Fonte (GDD §16.4, literal)**: "Um cliente modificado que solicita 'capturar ilha' sem condição prévia recebe recusa, e a ilha permanece neutra."
- **Operador**: fechar o aceite do MVP com evidência executável, sem inventar regras.
- **Captura (código atual)**: `sim` já tem `CodigoRecusa::AlavancaForaDeAlcance`; `crates/servidor/tests/rede.rs` cobre a forja de ação *inexistente* (`nao_existe`), não a de uma ação real de captura; o comentário do teste de duas partidas declara o critério fora daquela fatia.

## Restate neutro

O servidor autoritativo deve recusar um pedido de captura de ilha emitido sem a pré-condição de posição, e o estado da ilha deve permanecer neutro; falta prova automatizada desse critério na fatia de rede.

## NEEDS CLARIFICATION

Nenhuma.
