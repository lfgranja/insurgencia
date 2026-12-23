# Research - assets do mundo

## Fontes (locais, primárias no próprio repo)

- `assets/modulos/insurgencia-vanilla/mapas/*.glb` - props estáticos, cena única `Scene0`, sem materiais embutidos, dimensões em metros (barricada 3×2 m; ponte 4,2×1,4; nó 2,2×3,6; alavanca 0,9×0,9; ponto 1,4×0,7).
- `assets/manifest.json` - hash por conteúdo; gate `check_asset_manifest.py`.
- `crates/cliente/src/main.rs` - marcadores atuais: `spawnear_marcador` (nó/alavanca/ponto) e `sincronizar_marcadores_dinamicos` (barreira/ponte).
- Padrão já validado na spec 136: `WorldAssetRoot` como filho do marcador sincronizado + base colorida + escala derivada.

## O que muda

- Reaproveitar os GLB versionados; estados de barreira/ponte mapeados por PV com um helper puro e testado.

## O que não muda

- Regras do `sim`, hash, protocolo, rede, sincronização de posição/visibilidade e captura.
