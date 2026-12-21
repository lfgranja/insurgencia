# Concept: espectador compartilhado (118)

## Opções

- **A (recomendada)**: `EspectadorCompartilhado` em `insurgencia-rede`: thread constrói o `ClienteRede` espectador, publica o `Mundo` sob `Mutex` (clone), com `encerrar`/`Drop`; `Mundo` ganha `Clone`.
- **B**: cliente de rede como plugin Bevy dentro do app do cliente (arquitetura final, ciclo maior).
- **C**: não fazer.

## Recomendação

A agora; B quando o cliente integrar de fato.
