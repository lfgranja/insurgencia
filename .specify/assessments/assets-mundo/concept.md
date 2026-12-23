# Concept - opções

## Opção A - `spawnear_modelo` existente (recomendada)

- Reusar o helper da spec 136 (`WorldAssetRoot` filho + base colorida + escala), passando os caminhos dos props e a altura real de cada modelo.
- Prós: mesmo padrão já revisado e testado; sincronização existente continua valendo. Contras: material próprio do GLB é o padrão do loader (props sem material ficam claros).

## Opção B - extrair a malha do `Gltf` e aplicar material próprio

- Prós: cor no corpo. Contras: perde a cena, exige reagir ao carregamento; mais risco.

## Opção C - manter as primitivas

- Prós: zero risco. Contras: não atende o P0.

## Recomendação

A, com a generalização de `escala_modelo(altura_px, altura_modelo_m)` porque os props têm alturas reais diferentes do rig humanoide.
