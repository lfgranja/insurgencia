# Intake: toda a entrada na rede (122)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 3)**: as teclas do jogador viram `Comando` na rede.
- **Operador**: a fase 3 só fez o movimento (121); as habilidades continuam locais.
- **Captura (código atual)**: os sistemas `solicitar_*` enfileiram em `Mundo.comandos_pendentes` (via `agendar_comando`); no modo conectado `avancar_simulacao` está desligado e o mundo é substituído pelo espelho, então esses comandos são descartados.

## Restate neutro

No modo conectado, só o movimento chega ao servidor; os comandos das habilidades enfileirados localmente são descartados a cada substituição do espelho.

## NEEDS CLARIFICATION

Nenhuma.
