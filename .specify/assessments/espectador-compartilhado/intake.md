# Intake: espectador compartilhado (118)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 2)**: o cliente conecta, espelha e renderiza.
- **Operador**: seguir a fatia jogável.
- **Captura (código atual)**: `ClienteRede::novo_espectador` (116) roda no thread do teste; o `App` Bevy não é `Send` (constrói-se dentro da thread); `Mundo` só deriva `Debug`.

## Restate neutro

O cliente jogável precisa ler o espelho da rede sem bloquear o render; falta uma peça que publique esse espelho de forma verificável.

## NEEDS CLARIFICATION

Nenhuma.
