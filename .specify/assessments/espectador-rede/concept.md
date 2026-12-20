# Concept: espectador na rede (116)

## Opções

- **A (recomendada)**: `ClienteRede::novo_espectador` (flag `sem_comandos`) + `mundo()`; teste de loopback.
- **B**: um tipo `EspectadorRede` separado; duplica a máquina de conexão.
- **C**: não fazer.

## Recomendação

A: reusa conexão, espelho e protocolo; a fase 2 só consome.
