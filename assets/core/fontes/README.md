# Fontes do núcleo

Destino das fontes embarcadas pelo núcleo (fora de módulos).

- A fonte atual, Noto Sans Regular, **permanece** em `assets/fonts/NotoSans-Regular.ttf`,
  porque o cliente a carrega pelo caminho `fonts/NotoSans-Regular.ttf` a partir da raiz
  de `assets/`. Não mover sem mudar o carregamento no cliente.
- Toda fonte nova neste diretório exige linha prévia em `assets/manifest.json`
  (licença SPDX, URL do detentor, hash SHA-256) e, se OFL, o texto `OFL.txt`
  junto ao binário. Ver `docs/governance/asset-pipeline.md`.
