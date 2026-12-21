# Concept: cliente conecta ao servidor (119)

## Opções

- **A (recomendada)**: `--servidor <addr>` + `ModoRede` + `EspectadorCompartilhado` no recurso + sistema `PreUpdate` que substitui o mundo quando o tick avança + gate do avanço local. Entrada interativa fica para a fase 3.
- **B**: plugin Bevy de rede dentro do app do cliente (arquitetura final); ciclo maior.
- **C**: não fazer.

## Recomendação

A: prova o caminho fim a fim de leitura remota com o mínimo de mudança, mantendo o solo idêntico.
