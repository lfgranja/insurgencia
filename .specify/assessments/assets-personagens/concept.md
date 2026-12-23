# Concept - opções

## Opção A - `WorldAssetRoot` com GLB + base colorida (recomendada)

- A raiz do marcador mantém `Transform`/`Visibility` sincronizados; a cena GLB e uma base cilíndrica colorida são filhas.
- Prós: usa o asset como autoral, respeita skinning, sincronização existente continua valendo, sem dependência nova.
- Contras: o corpo usa o material padrão (branco); a cor fica na base.

## Opção B - Malha do GLB + material próprio

- Extrair a malha nomeada do `Gltf` carregado e aplicar `StandardMaterial` próprio.
- Prós: cor no corpo. Contras: perde skinning, exige reagir ao carregamento assíncrono e conhecer a API de `Gltf`; mais risco para o mesmo P0.

## Opção C - Manter as primitivas

- Prós: zero risco. Contras: não atende o P0 do operador.

## Recomendação

A, com a cor na base. Override de material no corpo pode vir num ciclo seguinte, com evidência própria.
