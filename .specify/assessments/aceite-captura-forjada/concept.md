# Concept: aceite de captura forjada (103)

## Opções

- **A (recomendada)**: parametrizar a forja do `ClienteRede` (ação + destino), expor `ServidorRede::ilhas_capturadas()` e testar `sinalizar_alavanca` fora de alcance; asserções: recusa exata, zero replicação, nenhuma ilha capturada, convergência.
- **B**: forjar diretamente `Mover`/comando no socket, sem API nova; menos legível e duplica o loop do cliente.
- **C**: não fazer (do-nothing); mantém o critério sem prova.

## Recomendação

A: menor superfície, reusa o caminho autoritativo existente, mantém `novo(..., forjado)` compatível.
