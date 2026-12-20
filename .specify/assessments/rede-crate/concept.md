# Concept: crate de rede compartilhado (114)

## Opções

- **A (recomendada)**: `crates/rede` (pacote `insurgencia-rede`) com `protocolo`; `servidor` depende e reexporta. Menor mudança, teste do protocolo no novo lar.
- **B**: mover `protocolo` + `rede` (conexão e cliente de teste) de uma vez. Maior, mais risco num ciclo.
- **C**: cliente depende de `insurgencia-servidor` diretamente (opção A do assess da fatia, descartada).

## Recomendação

A agora; B no próximo ciclo (fase 1 completa).
