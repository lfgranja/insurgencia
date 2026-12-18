# 01 — Inventário local revalidado (pesquisa de assets, 13/12/2026)

> Subagente de inventário local · Repositório:
> `/home/luis/development/MDMV/projetos/insurgencia` · Data: **13/12/2026**.
> Base comparada (12/12): `docs/research/2026-12-12-assets-insurgencia.md`,
> `assets/not-created/000__INDICE-nao-criados.md` (fechado às 10:09 de 12/12)
> e os 205 briefings `001–257` de `docs/research/briefings-assets-2026-12-12/`
> (diretório com 207 arquivos = 205 numerados + `000__INDICE` + `_TEMPLATE`).
> Método: só leitura e contagem no disco (`find`, `wc`, `python3` stdlib,
> `git status`/`git show`, `scripts/ci/check_asset_manifest.py`,
> parse do chunk JSON dos `.glb`). Nenhum asset criado/baixado, nenhum
> `cargo build`, nenhum stage/commit. Este arquivo é o único escrito por
> esta revalidação; todas as contagens abaixo são o retrato **antes** dele
> (ele soma +1 arquivo em `assets/not-created/_pesquisa-2026-12-13/`).
> Rótulos: **[EV local]** = comando real executado em 13/12/2026 nesta
> sessão, com saída resumida entre aspas. **[NV]** = não verificado aqui.

## 0. Resposta curta: o que mudou em 1 dia?

**Em 13/12/2026: nada.** **[EV local]**
`find . -path ./target -prune -o -path ./.git -prune -o -type f -newermt "2026-12-13 00:00" -print`
→ saída **vazia**. Idem restrito a `assets/ tools/ docs/research/briefings-assets-2026-12-12/`:
`count_today:0`. O único arquivo datado de 13/12 passa a ser este relatório.

**Todo o delta contra o índice 12/12 aconteceu em 12/12 à noite, depois do
snapshot da auditoria (10:09), entre 17:46 e 18:29.** **[EV local]**
`find assets tools -type f -newermt "2026-12-12 17:00"` →
**113 arquivos** (108 em `assets/` incluindo o `manifest.json` reescrito,
5 em `tools/`). Contagem por hora em `assets/ + tools/` (excl. `not-created/`):
`2026-12-07 23h: 2` · `2026-12-12 08h: 173` · `09h: 138` · `17h: 58` · `18h: 55`.
Ou seja: a auditoria das 09:51–10:09 descreve fielmente a manhã; a onda da
noite (GLBs de props/personagens, OGGs, texturas, painéis, mescla do
manifesto) **posterior ao fechamento do índice** não está refletida nas
contagens dele. Esta revalidação existe para dar essas contagens novas.

**Nada foi removido de forma detectável:** os artefatos citados como
existentes na manhã de 12/12 (2 arquivos de 07/12 em `assets/fonts/`,
fragmentos, spikes, fontes, ícones) continuam presentes hoje **[EV local]**
(`find`/`ls` abaixo). Remoção de algum arquivo não nomeado no índice de
12/12 é **[NV]** — o snapshot dele não traz lista nominal completa de disco.

## 1. Âncora do repo (inalterada no essencial, divergente no número)

| Item | 12/12 (índice/síntese) | 13/12 (hoje) |
|---|---|---|
| Branch atual | `feature/067-critico-ilha-meio` | `feature/067-critico-ilha-meio` **[EV local]** `git branch --show-current` → idem |
| HEAD | `f3f8e5e` | `f3f8e5e feat(sim): critico da Ilha Industrial…` **[EV local]** `git log --oneline -1` |
| `origin/dev` | `d96d17d…` (síntese citava 3.764 linhas) | `d96d17d7… Merge pull request #131 feature/086-greve-geral`; `git show origin/dev:crates/sim/src/lib.rs \| wc -l` → **4161** **[EV local]** |
| `crates/sim/src/lib.rs` local | 5 linhas (placeholder) | **5 linhas** **[EV local]** `wc -l` → `5`; conteúdo = comentários de placeholder |
| Diff local × `origin/dev` (sim) | — | `1 file changed, 4 insertions(+), 4160 deletions(-)` **[EV local]** `git diff --shortstat origin/dev -- crates/sim/src/lib.rs` |

Leitura: a divergência de âncora (§0.1 da síntese) **persiste**; o número de
`origin/dev` subiu de 3.764 (citado em 12/12) para **4.161** hoje — quando
`origin/dev` avançou é **[NV]** (não há fetch novo nesta sessão). Nenhuma
constante de sim pode ser travada a partir desta árvore local.

`git status --porcelain` hoje: **32 linhas** = `5 M` (`AGENTS.md`,
`Cargo.lock`, `OBJETIVO.md`, `ROADMAP.md`, `docs/research/index.md`) +
`4 AA` (conflito `specs/067-critico-ilha-meio/{checklists/quality,plan,spec,tasks}.md`) +
`23 ??` (dirs/arquivos não rastreados: `assets/{LICENSES,core,fonts/*,greybox,modulo.yaml,modulos,not-created,manifest.json,REUSE.toml,art-direction-brief.md}`,
`docs/{brand,governance/asset-pipeline.md,governance/spikes,research/2026-12-12-assets-insurgencia.md,research/briefings-assets-2026-12-12}`,
`scripts/ci/check_asset_manifest.py`, `tools/`, `.specify/memory/INBOX-…`).
**[EV local]** `git status --porcelain | cut -c1-2 | sort | uniq -c` →
`23 ?? / 4 AA / 5 M`. Contagens de não-rastreados (`git ls-files --others
--exclude-standard`): `assets/` = 316 (306 arquivos fora de `not-created/`
+ 12 de `not-created/` − 2 fontes rastreadas), `tools/` = 120,
`briefings…/` = 207. **[EV local]**

## 2. Árvore de `assets/` hoje

Comando-base: `find assets -type f` + soma de `st_size` (Python stdlib).

| Universo | Arquivos | Bytes |
|---|---:|---:|
| `assets/` inteiro (inclui `not-created/`) | 318 | 9.749.175 |
| `assets/not-created/` (auditoria 12/12, 12 `.md`) | 12 | 355.852 |
| **`assets/` fora de `not-created/`** | **306** | **9.393.323** |

Por extensão (fora de `not-created/`): `.png` 206 (3.314.242 B) · `.ttf` 13
(4.558.444 B) · `.glb` 31 (347.304 B) · `.md` 12 (18.493 B) · `.txt` 11
(58.460 B) · `.svg` 10 (36.834 B) · `.ogg` 7 (35.954 B) · `.json` 6
(244.066 B) · `.ktx2` 3 (617.501 B) · `.ico` 2 (26.545 B) · `.icns` 1
(121.143 B) · `.webmanifest` 1 (507 B) · `.yaml` 1 (257 B) · `.toml` 1
(2.166 B) · `.csv` 1 (11.407 B). **[EV local]**

Por diretório (fora de `not-created/`): `assets/core` 221 arq./2.825.738 B ·
`assets/fonts` 19/4.585.020 · `assets/modulos/insurgencia-vanilla` 57/
1.733.048 · `assets/LICENSES` 4/31.176 · raiz (`manifest.json`, `modulo.yaml`,
`REUSE.toml`, `art-direction-brief.md`) 4. **[EV local]**

Subárvore relevante (arquivos): `core/ui/paineis` 73 · `core/ui/icones` 64 ·
`core/ui/prompts` 43 (41 PNG Kenney + `LICENSE…txt` + `inventario.csv`) ·
`core/ui/marca` 18 · `core/ui/atlas` 8 (4 PNG + 4 JSON) · `core/ui/favicon`
8 · `core/ui/app` 4 (2 PNG + `.ico` + `.icns`) · `core/fontes` e `greybox`
só `README.md` · `modulos/…/mapas` 25 (24 `.glb` + README) ·
`modulos/…/personagens` 8 (7 `.glb` + README) · `modulos/…/audio` 8
(7 `.ogg` + README) · `modulos/…/texturas` 13 (9 `.png` + 3 `.ktx2` + README)
· `modulos/…/{fontes,regras,ui}` só README. **[EV local]**

### Existência por categoria (sim/não) — só `assets/` fora de `not-created/`

| Categoria | Existe? | Qtd / onde |
|---|---|---|
| Modelo `.glb` | **SIM** | 31 em `modulos/insurgencia-vanilla/{mapas 24, personagens 7}` |
| Modelo `.gltf` (texto) | NÃO | 0 |
| Áudio `.ogg` | **SIM** | 7 em `modulos/…/audio/` (ver §5.140–166) |
| Áudio `.wav` | **NÃO** | 0 em `assets/` e **0 no repo inteiro** (excl. `target/`/`.git`) **[EV local]** |
| Áudio `.mp3` / `.flac` | NÃO | 0 / 0 |
| Fonte `.ttf` | **SIM** | 13: 1 na raiz de `assets/fonts/` (`NotoSans-Regular.ttf`, 07/12) + 12 em subpastas por família (ver §5.010–024) |
| Fonte `.otf` / `.woff2` | NÃO | 0 / 0 |
| Textura `.png` | **SIM** | 206 (UI + 9 de módulo) |
| Textura `.ktx2` | **SIM** | 3 em `modulos/…/texturas/` (concreto, madeira, terra — 512) |
| Textura `.jpg/.jpeg/.webp` | NÃO | 0 / 0 / 0 |
| Vetor `.svg` | **SIM (autoria)** | 10: 6 lockups + 3 símbolos em `core/ui/marca/` + `favicon.svg` |
| Vídeo `.mp4/.webm/.mov/.gif` | **NÃO** | 0 no repo inteiro (excl. `target/`/`.git`) **[EV local]** |
| Editáveis `.blend` / `.kra` | NÃO | 0 / 0 |
| Ícone app `.ico` / `.icns` | **SIM** | `core/ui/app/icon-app.ico` + `icon-app.icns` + `favicon.ico` |

## 3. `assets/manifest.json` e o validador — a maior mudança

**[EV local]** `python3 scripts/ci/check_asset_manifest.py` (script existe,
13.507 B, 12/12 08:45) → saídaverbatim:
`check_asset_manifest: PASS (entradas=267 erros=0)`, **exit 0**.
Com `--release` → `REPROVADO (entradas=267 erros=9)`, exit 1: os 9
`planejado` (6 PNGs de lockup da marca + `docs/brand/folha-de-marca.png` +
piloto PNG/GLB em `tools/`) não entram em build de release. **[EV local]**

Comparado ao índice 12/12 ("1 entrada, 165 órfãos, REPROVADO"):

- `assets/manifest.json` (202.195 B, mtime 12/12 **18:29** — a última
  escrita da onda da noite) tem agora **chaves**
  `assets | modulo_id | schema_version | sha256_conteudo`, com
  `modulo_id=insurgencia-vanilla`, `schema_version=1`,
  `sha256_conteudo=ed23e532695b15382f0883b4c23cb464da979dfa65ba3d90c87beeb0a12d78a6`.
  **[EV local]** (leitura JSON stdlib)
- **267 entradas**: `estado` = `final` 258 / `planejado` 9; `licenca_spdx` =
  MIT 213 / CC0-1.0 41 / OFL-1.1 13; `data_aquisicao` = 2026-12-12 em 266 e
  2026-11-22 em 1 (a `NotoSans-Regular.ttf` da raiz). `tipo` = `dados` 136,
  `ui` 45, `modelo` 32, `fonte` 13, `textura` 13, `png` 10, `png-lockup` 6,
  `audio` 7, `png-derivado` 3, `png-folha` 1, `png-folha-teste` 1. **[EV local]**
- **Integridade entrada→disco:** 0 caminhos do manifesto ausentes no disco.
  **[EV local]** (cruzamento `Path(caminho).exists()` sobre as 267)
- **46 arquivos em `assets/` (fora de `not-created/`) sem entrada** — não
  reprovam o gate (o script só exige entrada para binários embarcáveis),
  mas o coordenador deve decidir se viram linhas: 4 textos de `LICENSES/`,
  `REUSE.toml`, `modulo.yaml`, `manifest.json`, 11 `README.md`/`OFL.txt`
  companheiros, `assets/art-direction-brief.md`, `assets/core/ui/tokens.json`,
  4 JSON de atlas, 10 `.svg` mestres, 2 `.ico`, 1 `.icns`,
  `site.webmanifest`, `LICENSE-kenney-input-prompts.txt`, `inventario.csv`.
  **[EV local]** (diferença disco × `caminho` do manifesto)
- **Perda de rastreabilidade na mescla:** 177 das 267 entradas de UI têm
  `id` = slug do caminho (`assets_core_ui_icones_hab-…_png`), **sem o número
  do briefing** (`013`–`024`). Só 72 entradas carregam código explícito no
  `id` (`002`, `003`, `007`–`012`, `030`–`034`, `040`–`044`, `055`–`059`,
  `080`–`083`, `120`–`121`, `140`–`146`, `170`–`172`, `180`, `200`–`201`). **[EV local]**
- O manifesto inclui **7 caminhos fora de `assets/`** (2 do piloto-003 em
  `tools/originals/`, 4 derivados/teste de marca em `tools/originals/marca/`,
  1 `docs/brand/folha-de-marca.png`). **[EV local]**

### Fragmentos (`tools/originals/manifest-fragments/`) — estado

4 arquivos, inalterados desde a manhã de 12/12 **[EV local]**
(`find … -printf '%TY-%Tm-%Td %TH:%TM'`):
`001-002-008-009.json` (33.690 B, 08:52, chave `assets`, **52** entradas) ·
`003.json` (16.061 B, 08:47, chave `arquivos`, **22**) ·
`007-010-012.json` (22.978 B, 08:50, chave `arquivos`, **17**) ·
`013-024.json` (62.658 B, 09:03, chaves `fragmento/data/…/arquivos`, **213**).
Total dos fragmentos: 304 entradas, com schemas ainda divergentes entre si.
O manifesto mesclado (267) **não** é a concatenação crua (304): houve
normalização/dedupe, mas o mapa fragmento→linha mesclada não foi auditado
item a item nesta sessão **[NV]** — nem os fragmentos foram apagados.

## 4. Spikes (`tools/spike-*`) e ferramentas

| Spike | Arquivos | Estado em 13/12 |
|---|---:|---|
| `tools/spike-gltf/` (004) | 8 (227.307 B) | `assets/boneco-teste.glb` 12.320 B (08:46) + cópia na raiz reescrita 12/12 **18:06** (41.140 B) + `gen_boneco.py` + `src/main.rs` (09:51) + `validator-report.json`/`validator-stderr.txt` (08:46): `Errors: 0, Warnings: 0, Infos: 0, Hints: 9`, `numErrors: 0` **[EV local]**. Sem veredito novo arquivado; run headless `Scene(0)/Animation(0)` permanece **[NV]** |
| `tools/spike-hanabi/` (005) | 5 (11.285 B) | `gas-aerossol.effect` + `.params.json` + `radial.png` + `Cargo.toml`/`src/main.rs`, todos da manhã (08:47–08:48). Nenhum arquivo da noite; `cargo check` do spike **[NV]** (build proibido nesta tarefa) |
| `tools/spike-captura/` (006) | 2 (6.368 B) | Só `Cargo.toml` + `src/main.rs` (08:47). **0 frames, 0 MP4** **[EV local]** `find … -name '*.png' -o -name '*.mp4'` → só o `radial.png` do hanabi |

Ferramentas no PATH hoje **[EV local]** (`command -v` / `--version`):
`blender` **presente** (Blender 5.2.4 LTS) e `inkscape` **presente**
(1.4.4) — **delta real contra a auditoria da manhã de 12/12**, que os
registrava ausentes; `toktx` presente; `gltf-validator` (CLI) ausente
(só o relatório do spike); `basisu` ausente; `ffmpeg` presente.
Presença ≠ uso: os SVGs de lockup regerados à noite ainda trazem o
comentário `LOCKUP PROVISORIO [NV ate 011]: <text> … glifos NAO convertidos
em contornos` **[EV local]** `grep` no SVG — ou seja, o bloqueio de contorno
de texto **não** foi resolvido pela simples presença do Inkscape.

**Cliente não consome nenhum asset novo:** **[EV local]**
`grep -n "hanabi\|\.glb\|\.ogg\|EffectAsset\|SkinnedMesh\|AnimationPlayer"
crates/cliente/src/main.rs` → nenhum match; `criar_avatar` segue sendo a
única construção de avatar (linhas 467/595), e `crates/cliente/src/main.rs`
não consta modificado no `git status`. Integração de UI/telas/VFX/captura
continua travada pela âncora (§1). `tools/originals/` tem 105 arquivos
(inclui `gen_rig_hum01.py`, 12/12 18:05 — fonte dos GLBs de personagem — e
as 3 amostras `fontes-007/*.png`, 17:46). **[EV local]**

## 5. Deltas item a item por fatia (baseline = índice `000` de 12/12, 10:09)

Critério desta revalidação — duas camadas, para não inflar "criado":
**(a) arquivo** existe em `assets/` (e/ou no manifesto) hoje;
**(b) entregável do briefing** está completo como especificado.
Os GLBs da noite de 12/12 são, por parse do chunk JSON **[EV local]**
(Python `struct`/`json` sobre cada `.glb`): mapas = 1 mesh / 1 nó / 0 skins /
0 animações / 0 materiais / 0 imagens / sem `extensionsUsed`; personagens =
1 mesh / 18 nós / 1 skin `RI-HUM-01` / 3 animações de teste
(`hit_teste`, `idle_teste`, `walk_teste`) / 0 materiais / 0 imagens.
Por isso avanço de **arquivo** ≠ `CRIADO` de briefing: no máximo `PARCIAL`
(greybox) para os IDs tocados, salvo indicação contrária. Hashes dos 7 GLBs
de personagem: **5 conteúdos únicos** em 7 arquivos — `guerreiro.glb` ≡
`pnj_defensor_milicia.glb` (`f876247a9d1a…`) e `campones.glb` ≡
`sudito_trabalhador.glb` (`0c46365004af…`), os demais distintos por ≤4 B de
tamanho. **[EV local]** (SHA-256 truncado dos arquivos)

### 001–009 — fundações/spikes
Baseline (73 subitens): 25 criado-embarcado · 11 fora · 14 parcial ·
2 planejado · 15 não-criado · 6 bloqueado.
- **003 (manifesto): DELTA PRINCIPAL.** 1 entrada → **267, PASS exit 0**
  (§3). Subitem `003-2` sai de PARCIAL para CRIADO-EMBARCADO como arquivo;
  permanece o FAIL de `--release` (9 `planejado`). É o bloqueador nº 1 do
  índice 000 resolvido **no disco local** (não rastreado/committado).
- **002 (marca/lockups):** 12 arquivos regerados 18:10–18:11
  (6 SVG + 6 PNG de lockup) **[EV local]** mtimes; mas o aviso de provisório
  persiste no SVG e os 6 PNGs seguem `planejado` no manifesto → **sem
  mudança de status** (PLANEJADO).
- **004 (spike glTF):** `boneco-teste.glb` da raiz reescrito 18:06
  (41.140 B); relatório do validator (manhã) com 0 erros. Run/veredito
  arquivado: **[NV]** — sem delta de status provado.
- **005 (hanabi) / 006 (captura): nenhum delta** — arquivos idênticos aos
  da manhã (§4); 006 continua com 0 frames.
- **007 (spike textura/fonte):** +3 `.ktx2` 512 em `modulos/…/texturas/`
  (18:29) e +3 amostras PNG em `tools/originals/fontes-007/` (17:46).
  Arquivo sim; loader no cliente **[NV]**.
- **001, 008, 009:** nenhum arquivo da noite; o manifesto agora referencia
  favicon (5 entradas) e ícone-app (2). Sem delta de arquivo.

### 010–024 — fontes/UI núcleo
Baseline (118 subitens): 29 criado · 37 fora/parcial · 31 não · 21 bloqueado.
- **Fontes 010–012: sem delta** (12 TTFs da manhã; hoje 13 com a raiz de
  07/12 duplicando `NotoSans-Regular`). Arquivos: `noto-sans` 4 (Regular,
  SemiBold, Bold, ExtraBold) · `oswald` 3 (Medium, SemiBold, Bold) ·
  `anton` 1 · `atkinson-hyperlegible-next` 2 · `noto-sans-mono` 2. **[EV local]**
- **Painéis 013/016/017/022 (+014/015): +44 PNGs às 17:47** em
  `assets/core/ui/paineis/` (variantes de botão primário/secundário/
  destrutivo, checkbox, radio, campo, slider, scrollbar, tooltip, toast,
  divisor, cadeado, pips de fôlego, barras de canalização/custo,
  `painel-recursos-compacto`, molduras de minimapa) **[EV local]** mtimes.
  Hoje `paineis/` = 73 arquivos / 72 entradas de manifesto.
- **014:** 3 entradas (`slot-qwer`, `slot-ult`, `slot-ult-sem-selo`).
  **015:** 1 (`anel-sincronia-base`). **016:** 3 (`barra-canalizacao{,-cheia,-vazia}`).
  **017:** 2 (`painel-recursos{,-compacto}`). **022:** 3 (`legenda-*`).
  **023:** atlas 4 PNG + 4 JSON (os JSON são órfãos do manifesto, §3).
  **018:** 41 PNGs Kenney (manhã, sem delta). **019–021:** 64 ícones em
  `icones/` (63 da manhã + `seta-direcao.png` às 17:47) **[EV local]**.
- **Status:** nenhum ID 010–024 vira CRIADO integral por esta revalidação —
  shader cônico de recarga, anel paramétrico, testes cegos e integração no
  cliente seguem pendentes na baseline e o cliente não referencia os
  arquivos (§4). Delta = **+45 arquivos** (44 paineis + 1 ícone), contagem
  de subitens inalterada **[NV]** sem re-auditoria semântica.

### 030–051 — rig/props P0
Baseline (133 linhas): 0 criado · 2 fora + 7 parcial · 78 não · 46 bloqueado.
- **040 barricada:** +3 GLBs noturnos (`intacta`, `danificada`, `destruida`).
  **041 ponte:** +6 (`esqueleto`, `terco_1`, `terco_2`, `pronta`,
  `danificada`, `destruida_flutuante`). **042 alavancas:** +6 (`base`,
  `haste`, `trava`, `entalhe_1/2/3`). **043 placas:** +4 (`laje`, `segmento`,
  `cancela`, `bico`). **044 marcador:** +1 (`marcador_ilha_obelisco`).
  Total **20 GLBs** em `mapas/`, cada um 1 mesh primitivo sem material/
  textura/animação **[EV local]** parse → linhas desses IDs:
  NAO/PARCIAL → **PARCIAL (greybox em arquivo)**; nenhum vira CRIADO.
- **030 rig RI-HUM-01:** template skinned existe nos 7 GLBs de personagem
  (skin `RI-HUM-01`, 18 nós, 3 clipes `*_teste`) gerado por
  `tools/originals/gen_rig_hum01.py` (18:05) → PARCIAL reforçado; **031**
  biblioteca comum segue com só 3 clipes de teste (não a biblioteca do
  briefing a [NV] conferir nome a nome), **032** quadrúpede 0 arquivos,
  **033** clipes originais 0, **034** retarget **[NV]**, **035** facial 0.
  Atenção: o manifesto rotula esses GLBs como `personagem_030_…` a
  `personagem_034_…`, mas o conteúdo é o elenco de funções (briefings
  070–074) — a numeração do manifesto **não** é a do briefing aqui.
- **045–048 coleta, 049 nós, 050 armadilha, 051 bandeiras:** 0 arquivos
  próprios (o `ponto_coleta_caixote.glb` e o `no_controle_central.glb` da
  noite estão rotulados `prop_080`/`prop_081` no manifesto — ver 080–110;
  não contar em dobro).

### 055–079 — VFX/funções
Baseline: 0 criado · 1 fora (spike gás) · 12 não · 9 bloqueado (22 IDs).
- **055–059:** +1 PNG cada em `texturas/` (`vfx-gas-lacrimogeneo` 17:51,
  `vfx-faisca-ataque`, `vfx-onda-propaganda`, `vfx-poeira-burst`,
  `vfx-escudo-pulso` 18:16). Textura de sprite ≠ sistema de partículas/
  efeito: IDs → PARCIAL (1 textura), 060–066 sem nenhum arquivo novo.
- **070–074 funções:** +5 GLBs (intelectual, artesão, agitador, camponês,
  guerreiro) — mas são **5 hashes do mesmo rig** (§5 cabeçalho), sem
  silhuetas/ferramentas distintas provadas **[EV local]** parse (1 mesh,
  0 materiais). **075 Aliança Mercantil: 0 arquivos.** IDs 070–074 →
  PARCIAL (template), 075 permanece NAO-CRIADO.
- **076 Súdito-trabalhador / 077 guarda / 078 animal / 079 turnarounds:**
  ver 120–131 para os 2 GLBs de PNJ; animal e turnarounds seguem com 0.

### 080–110 — ambiente/props P1
Baseline (27 IDs): 0 criado · 5 parcial · 9 não · 13 bloqueado.
- **+4 GLBs genéricos** em `mapas/` (18:16–18:17): `ponto_coleta_caixote`,
  `no_controle_central`, `arvore_tropical_lowpoly`, `rocha_costeira_lowpoly`
  (1 mesh cada). Correspondência semântica aproximada: vegetação (084),
  rochas (085), Ilha Central/Nó (093/049), coleta (045) — o manifesto os
  rotula `prop_080`–`083`, que **não** são os IDs dos briefings 080–083
  (terreno/talude/águas/céu, todos sem arquivo). No máximo 4 IDs tocados
  como PARCIAL greybox; terreno, águas, céu, cidade, industrial, Delta,
  pontes definitivas, oficina, máquinas, aqueduto, caravana, barca etc.:
  **0 arquivos novos**.

### 120–131 — variantes/PNJ/fauna
Baseline (103 subitens): 0 criado · 103 não-criado (12 IDs).
- **+2 GLBs:** `pnj_defensor_milicia.glb` e `sudito_trabalhador.glb`
  (18:17) — cópias do rig (`guerreiro`/`campones`, §5). Arquivo sim;
  entregável do briefing (variante Corporação, PNJ completo, fauna,
  acessibilidade corporal, impostores, diversidade) **não**: 120
  variantes, 122 miliciano, 123 policial, 124 negociação, 126 negociante,
  127–128 fauna, 129–131 acessibilidade/diversidade seguem com 0 arquivos
  próprios. Contagem de briefing inalterada; arquivos da fatia: 0 → 2.

### 140–166 — áudio/música
Baseline: 0 criado · ~176–182 arquivos planejados não-criados · 161–163
bloqueados por gate de design.
- **+7 `.ogg`** em `modulos/…/audio/`: `sfx-sincronia-pulso` (17:52),
  `sfx-coleta-materiais`, `sfx-construir-barricada`, `sfx-ataque-forte`,
  `sfx-alavanca-acionar` (18:17), `sfx-gas-lacrimogeneo`, `sfx-ui-clique`
  (18:18) — 1 por sistema tocado, 35.954 B somados **[EV local]**.
  O manifesto os rotula `audio_140_…` a `audio_146_…`; pelos briefings,
  140 é o manifesto de aquisição e 141–149 são os catálogos — ou seja,
  **7 arquivos contra ~176–182 planejados (≈4%)**, sem WAV masters (0 no
  repo), sem vozes (150–151), sem nenhum bed de ambiente (152–155) e sem
  música/stems (160–166). Gate 161–163 intacto.

### 170–189 — texturas/cartazes
Baseline (20 IDs): 0 criado · 9 não · 11 bloqueado.
- **+4 PNGs** em `texturas/`: `tex-concreto-industrial-512` (17:52),
  `tex-madeira-tabua-512` e `tex-terra-batida-512` (18:18),
  `cartaz-autogestao-512` (18:18); **+3 `.ktx2`** correspondentes (18:29,
  contabilizados também em 007). Sem conjuntos PBR completos (nenhum
  par `nor_gl`/`rough` por extensão no disco **[EV local]** find) e sem
  cartazes COM/CORP ×3 estados, murais, key art, concepts, retratos:
  173–177, 181–189 com 0 arquivos. IDs tocados: no máximo 170, 172, 178/180
  como PARCIAL (1 textura/cartaz) — o rótulo `tex_171_terra_batida` do
  manifesto não corresponde ao briefing 171 (ferrugem/chapa industrial).

### 200–218 — UI telas
Baseline (19 IDs): 0 criado · 4 parcial (só texto HUD) · 10 não · 5 bloqueado.
- **+2 PNGs:** `tela-vitoria-banner.png` (18:18) e `tela-derrota-banner.png`
  (18:19) em `core/ui/paineis/`, rotulados `ui_200`/`ui_201` no manifesto.
  As **telas** (componente no cliente) continuam inexistentes: o cliente
  não referencia assets (§4) e não foi modificado. 200/201 → PARCIAL
  (banner em arquivo); demais IDs sem delta (molduras de minimapa e painéis
  da noite são da fatia 010–024 por origem — não inflar aqui).

### 220–239 — vídeo
Baseline (20 IDs): 0 criado/fora · 2 não · 18 bloqueado.
- **Nenhum delta.** 0 arquivos `.mp4/.webm/.mov/.gif` no repo **[EV local]**;
  `spike-captura` inalterado com 2 arquivos e 0 frames (§4). As sequências
  in-engine seguem bloqueadas pela âncora (§1) e sem captura.

### 240–257 — distribuição
Baseline (18 IDs): 0 criado · 3 parcial · 1 não (257) · 14 bloqueado.
- **Nenhum delta de distribuição:** nenhum derivado Steam/itch/GitHub/
  press-kit/social no disco **[EV local]** (árvore de `assets/` = só
  `core/fonts/modulos/LICENSES` + raiz; `docs/brand/` só tem a folha de
  marca da manhã). Os lockups regerados à noite contam na origem (002),
  não aqui. A mescla do manifesto (§3) melhora a auditabilidade de 255,
  mas nenhum entregável 240–257 foi criado. `COPYRIGHT.txt` (257) não
  consta entre os modificados de hoje **[EV local]** `git status` (§1) —
  status dele **[NV]** (não reaberto nesta sessão).

## 6. Tabela atualizada para o índice 13/12 (para o coordenador colar)

Baseline = contagens de subitens/linhas do índice `000` de 12/12 10:09.
"Arquivos hoje" = arquivos em `assets/` (fora de `not-created/`) atribuíveis
à fatia por manifesto/caminho na noite de 12/12 + manhã — com os desvios de
rotulagem do manifesto assinalados em §5 (não somar cross-refs em dobro).

| Fatia | IDs | Baseline 12/12 (criado/fora-parcial/não/bloq.) | Arquivos hoje atribuíveis | Delta 12/12→13/12 |
|---|---:|---|---:|---|
| 001–009 fundações/spikes | 9 | 25 / 11+14+2 / 15 / 6 (73 subit.) | manifesto 267 PASS; lockups 12 regerados; ktx2 ×3 | **003-2 PARCIAL→CRIADO** (mín. +1 subit.); resto inalterado |
| 010–024 fontes/UI | 15 | 29 / 37 / 31 / 21 (118 subit.) | 12 TTFs; ícones 64; prompts 41; paineis 72 + banners 2* | **+45 arquivos** (44 paineis + 1 ícone); 0 ID vira CRIADO integral |
| 030–051 rig/props P0 | 18 | 0 / 2+7 / 78 / 46 (133 linhas) | props GLB 20 (040–044); template RI-HUM-01 | 20 linhas → PARCIAL greybox; 0 CRIADO |
| 055–079 VFX/funções | 22 | 0 / 1 / 12 / 9 | vfx PNG 5 (055–059); personagens GLB 5 (070–074) | 10 IDs → PARCIAL; 075 segue 0 |
| 080–110 ambiente | 27 | 0 / 5 / 9 / 13 | GLB genéricos 4 | ≤4 IDs → PARCIAL greybox (rótulo manifesto ≠ briefing) |
| 120–131 PNJ/fauna | 12 | 0 / 0 / 103 subit. / 0* | GLB cópias do rig 2 | arquivos 0→2; briefing segue 0/103 |
| 140–166 áudio/música | 25 | 0 / 0 / ~176–182 / 161–163 gate | OGG 7 | **7 de ~180 (≈4%)**; WAV/vozes/beds/música = 0 |
| 170–189 texturas/cartazes | 20 | 0 / 0 / 9 IDs / 11 IDs | tex PNG 3 + cartaz 1 (+ ktx2 3 de 007) | ≤4 IDs → PARCIAL; sem PBR completo |
| 200–218 UI telas | 19 | 0 / 4 / 10 / 5 | banners vitória/derrota 2* | 200–201 → PARCIAL (arquivo); telas no cliente = 0 |
| 220–239 vídeo | 20 | 0 / 0 / 2 / 18 | 0 | **nenhum** (0 mp4/webm; spike 2 arq.) |
| 240–257 distribuição | 18 | 0 / 3 / 1 / 14 | 0 derivados | **nenhum** |

\* banners de vitória/derrota estão em `core/ui/paineis/` e entram nos 72
de 010–024 por diretório; por briefing são 200/201. Total do manifesto
(267) = 258 `final` + 9 `planejado`; disco fora de `not-created/` = 306
arquivos (39 sem entrada são `.svg`/`.ico`/`.icns`/JSON/auxiliares — §3).
\* Baseline 120–131: os 12 IDs são NAO-CRIADO com bloqueadores por linha.

## 7. [NV] consolidado desta revalidação

1. Recontagem semântica subitem a subitem dos 205 briefings **não** refeita:
   os deltas acima são por arquivo/manifesto/mtime contra o índice de
   12/12; viradas de status além das marcadas "mínimo provado" são **[NV]**.
2. Data em que `origin/dev` passou de 3.764 → 4.161 linhas **[NV]**
   (sem fetch nesta sessão); qualidade/visual dos GLBs/PNGs/OGGs da noite
   (tris reais, loudness, legibilidade) **[NV]** — aqui só houve parse de
   contêiner (meshes/nós/skins/animações/extensões) e hashes.
3. Mapa fragmento (304) → manifesto mesclado (267): deduplicações exatas
   **[NV]**; runs dos spikes 004–007 em build/headless **[NV]** (build
   proibido nesta tarefa); integração dos assets no cliente = 0 por `grep`
   **[EV local]**, mas playtest/render **[NV]**.
4. Remoção de arquivo não nomeado no índice de 12/12: **[NV]** (ver §0).

*Fim. Nenhum asset criado/baixado/alterado por esta revalidação; único
arquivo escrito: este `01-inventario-local.md`.*
