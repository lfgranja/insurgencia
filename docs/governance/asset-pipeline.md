# Pipeline de assets — manifesto, licenças e QA fail-closed

Documento travado do briefing `003` (`docs/research/briefings-assets-2026-12-12/003__manifesto-pipeline-qa.md`).
Nenhum campo novo entra no esquema sem revisão deste arquivo. Termos estrangeiros
glossados na primeira ocorrência; nomes de arquivo/campos ficam em ASCII estável.

*Fail-closed* = recusa continuar sem evidência completa: qualquer passo da ordem
abaixo reprovado ⇒ o asset não entra no pacote.

## Estrutura em `assets/`

| Caminho | Papel |
|---|---|
| `assets/modulo.yaml` | Identidade do pacote: `id: insurgencia-vanilla`, `versao: 0.1.0`, `protocolo: 1` (trocados no *handshake*, GDD §14.2) |
| `assets/manifest.json` | Proveniência por arquivo embarcado (`schema_version: 1`) + `sha256_conteudo` |
| `assets/LICENSES/<SPDX-ID>.txt` | Um texto integral por licença efetivamente usada (regra REUSE 3.3 de nomeação) |
| `assets/REUSE.toml` | `version = 1` + `[[annotations]]` por diretório/arquivo (`path`, `precedence`, `SPDX-FileCopyrightText`, `SPDX-License-Identifier`) |
| `assets/fonts/` | Fonte atual do cliente (Noto Sans). O cliente carrega `fonts/NotoSans-Regular.ttf` a partir da raiz de `assets/` — **não mover** sem mudar o carregamento |
| `assets/core/fontes/`, `assets/core/ui/` | Alvos de embarque do núcleo |
| `assets/modulos/insurgencia-vanilla/{personagens,mapas,texturas,audio,ui,fontes,regras}/` | Categorias do módulo piloto |
| `assets/greybox/` | Só README: placeholder provisório vive em código procedural, sem binário e sem linha no manifesto |

Editáveis (`.blend`, WAV master, SVG-mestre, `.kra`) ficam **fora** do pacote,
em `tools/originals/`. Só binário de runtime entra em `assets/`.

### Textos de licença arquivados nesta onda (2026-12-12)

| Arquivo | Origem (fonte primária) | Obtenção |
|---|---|---|
| `assets/LICENSES/OFL-1.1.txt` | `assets/fonts/OFL.txt` (companheiro da fonte, já versionado) | cópia local em 2026-12-12 |
| `assets/LICENSES/CC0-1.0.txt` | https://creativecommons.org/publicdomain/zero/1.0/legalcode.txt | `curl` em 2026-12-12 |
| `assets/LICENSES/CC-BY-4.0.txt` | https://creativecommons.org/licenses/by/4.0/legalcode.txt | `curl` em 2026-12-12 |
| `assets/LICENSES/MIT.txt` | `LICENSE` da raiz do repositório (MIT do projeto) | cópia local em 2026-12-12 |

Licença futura só entra com snapshot datado da página do detentor no momento
da aquisição (nunca blog/memória) e arquivo `LICENSES/<SPDX-ID>.txt`.

## Esquema travado do manifesto (`schema_version: 1`)

Topo: `schema_version` (=1), `modulo_id`, `sha256_conteudo`, `assets` (lista).

| Campo por asset | Tipo / regra |
|---|---|
| `id` | texto estável único no manifesto |
| `caminho` | relativo à raiz do repo, com `/`, sem `..`; único |
| `tipo` | texto (`fonte`, `modelo`, `textura`, `audio`, `ui`, `dados`, …) |
| `estado` | `greybox` \| `final` \| `planejado`; greybox não gera linha de arquivo; `planejado` reprova com `--release` |
| `licenca_spdx` | identificador SPDX exato da lista SPDX (fora da lista: `LicenseRef-<id>`); texto integral obrigatório em `LICENSES/<licenca_spdx>.txt`; OFL exige ainda `OFL.txt` companheiro ao lado do binário |
| `fonte_url` | URL da página **do detentor** no download; `null` só para autoria própria |
| `autor` | detentor/autor como declarado na fonte |
| `data_aquisicao` | data ISO `AAAA-MM-DD` da aquisição/registro |
| `sha256` | SHA-256 hex minúsculo do arquivo **embarcado**; conversão gera hash novo |
| `bytes` | tamanho em bytes do arquivo embarcado |
| `restricoes` | lista; reproduzir NC/ND/SA/QAL explicitamente quando existirem (NC/ND/SA estão fora do pacote) |
| `tecnico.triangulos` | inteiro medido ou `null` (não aplicável/não declarado) |
| `tecnico.textura_max` | `null`, inteiro, `"WxH"`/`"W×H"`, par `[largura, altura]` ou `{largura, altura}`; teto 2048×2048 |
| `tecnico.alpha` | booleano/`null` |
| `tecnico.loudness` | pico verdadeiro medido (dBTP) ou `null` |
| `verificacao.gltf_validator` | referência ao relatório JSON arquivado ou `null` |
| `verificacao.raster_qa` | referência à contact-sheet/relatório ou `null` |
| `verificacao.em_engine` | onde foi conferido no cliente ou `null` |
| `verificacao.aprovado_por` | quem aprovou com relatório em mãos ou `null`; “aprovado” sem relatório = reprovado |

Política de aceite: CC0-1.0, CC BY com crédito, OFL-1.1 (com texto junto),
original com cessão escrita FOSS, ISC/MIT/Apache-2.0. Fora do pacote:
CC BY-SA, qualquer `-NC`/`-ND`, assinaturas não transferíveis a fork.

### `sha256_conteudo` (valor do handshake, GDD §14.2)

SHA-256 (hex) sobre a concatenação, em UTF-8, das linhas ordenadas por
`caminho`:

```text
caminho + "\0" + sha256hex(caminho) + "\n"      (uma linha por arquivo)
```

Cobertura: todas as entradas de `assets` **mais** os auxiliares sob `assets/`
(textos em `assets/LICENSES/`, `assets/REUSE.toml` e todo `README.md`),
excluindo `assets/manifest.json` e `assets/modulo.yaml`. É exatamente o que
`scripts/ci/check_asset_manifest.py::calcular_sha256_conteudo` recalcula —
use essa função, nunca recalcule na mão.

## Tetos

| Teto | Valor | Fonte |
|---|---|---|
| Pacote de módulo | ≤ 25 MB (o validador usa 25 MiB = 26214400 bytes sobre a soma das entradas) | GDD §14.1 |
| Cliente | ≤ 100 MB | GDD §14.1 (fora do validador) |
| Textura | ≤ 2048×2048, declarada em `tecnico.textura_max` | GDD §14.1 |
| Personagem | ≤ 10000 triângulos, declarados em `tecnico.triangulos` | GDD §14.1 |
| Áudio | pico ≤ −1 dBTP medido | síntese §11.2 |
| Repartição por categoria | proposta na síntese §11.3 (personagens+mapas 10 MB; texturas 8 MB; áudio 4 MB; UI 1,5 MB; fontes 0,5 MB; dados 0,9 MB; manifesto/licenças 0,1 MB) | proposta de engenharia |

## Ordem QA fail-closed (13 passos)

Nenhum asset entra sem passar **todos**; a ordem é a de execução:

1. Linha no manifesto existe **antes** da cópia do arquivo para o git (arquivo órfão reprova o validador).
2. Snapshot datado da licença em `LICENSES/<SPDX-ID>.txt`.
3. `sha256` confere com o arquivo embarcado; arquivo convertido tem hash novo + registro de edição/origem.
4. Normalização no DCC registrada (transforms aplicados, pivô, colisão separada).
5. glTF-Validator (Khronos) exit 0 e relatório JSON arquivado.
6. Allowlist de extensões: sem `KHR_draco_mesh_compression`, `EXT_meshopt_compression`, `KHR_meshopt_compression`, `KHR_texture_basisu`, `EXT_texture_webp`, `KHR_mesh_quantization`, `EXT_mesh_gpu_instancing` no glTF.
7. Triângulos ≤ teto da categoria (personagem ≤ 10000).
8. Raster QA: alpha real conferido, escala nativa, contact-sheet arquivada.
9. Textura ≤ 2048² e sem perfil ICC embutido indevido.
10. Áudio: pico ≤ −1 dBTP medido (ferramenta exata a registrar quando medida).
11. Fonte: texto OFL junto ao binário + conferência do nome reservado (RFN) no identificador SPDX.
12. Σ bytes por categoria e do pacote ≤ tetos (25 MB pacote / 100 MB cliente).
13. Smoke no cliente minimizado em resolução nativa sem erro de asset ausente.

O que `scripts/ci/check_asset_manifest.py` automatiza hoje: passos 1 (órfão +
registro), 2 (texto presente), 3 (hash/bytes), 6 (allowlist, parse do chunk
JSON do GLB), 7 e 9 (só quando declarados), 12 (soma do pacote) e o
`sha256_conteudo`. Passos 4, 5, 8, 10, 11 (RFN além do companheiro OFL) e 13
são conferência manual com relatório arquivado em `verificacao` — ferramenta
oficial de um passo não executada não vira “aprovado”.

## Como registrar um asset novo (passo a passo)

1. **Antes de copiar qualquer arquivo**: baixe da página do detentor, anote
   `fonte_url`, `autor` e a data; confira o identificador SPDX na lista oficial.
2. Arquive o texto integral da licença em `assets/LICENSES/<SPDX-ID>.txt`
   (snapshot datado; se já existir, confira byte a byte com a fonte).
3. Normalize/converta **fora** do pacote quando aplicável (DCC/armazenar o
   editável em `tools/originals/`); o hash vale para o arquivo final embarcado.
4. Rode os passos QA aplicáveis ao tipo (13 acima) e guarde os relatórios;
   meça `tecnico` (triângulos, textura máxima, alpha, loudness) — nunca de cabeça.
5. Crie a entrada no manifesto com todos os campos obrigatórios do esquema
   travado; `estado: planejado` enquanto não passar em todos os passos.
6. Adicione/ajuste a anotação em `assets/REUSE.toml` quando a licença do
   diretório mudar (binário sem comentário: anotação por diretório/arquivo ou
   `<arquivo>.license` adjacente).
7. Recalcule `sha256_conteudo` com
   `check_asset_manifest.calcular_sha256_conteudo` (importe o módulo; não
   recalcule na mão) já com a entrada nova e os auxiliares finais.
8. Valide: `python3 scripts/ci/check_asset_manifest.py` (exit 0) e, para
   build de jogador, também `--release`.
9. Só então copie o arquivo para `assets/<categoria>/` e faça o commit com
   caminhos explícitos (nunca `git add` amplo).
10. Asset convertido depois (ex.: PNG→GLB) = entrada nova com hash novo,
    `fonte_url` da origem e registro da edição; nunca reutilize o hash antigo.

Uso do validador:

```bash
python3 scripts/ci/check_asset_manifest.py              # valida assets/manifest.json
python3 scripts/ci/check_asset_manifest.py --release    # idem, sem estado=planejado
python3 scripts/ci/check_asset_manifest.py --json       # resumo legível por máquina
python3 scripts/ci/check_asset_manifest.py --manifest <cópia> --root <raiz>  # testes negativos / pilotos
```

Exit 0 = PASS, 1 = REPROVADO (erros em pt-BR, um por linha). O manifesto real
nunca é usado como alvo de teste negativo: copie para `/tmp/opencode/` (ou
equivalente) e aponte `--manifest` para a cópia.

## Piloto 003 (fora do pacote)

`tools/originals/piloto-003/` guarda o piloto sintético de fundação
(`triangulo-teste.glb` mínimo válido com POSITION/NORMAL, sem extensões
proibidas, gerado por `gerar_piloto.py` com `struct`+`json`; `piloto.png`
64×64 via PIL). Ele foi validado pelo validador com um manifesto temporário
(manifesto real + 2 entradas do piloto, `estado: planejado`) e **não embarca**:
em `--release` o temporário reprova justamente pelo estado planejado.
