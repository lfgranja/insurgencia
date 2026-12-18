# 000 — Índice: assets ainda não criados (revalidação 13/12/2026)

> **Supersede parcial de** [`000__INDICE-nao-criados.md`](000__INDICE-nao-criados.md)
> (auditoria de 12/12/2026, 10:09). As listas itemizadas por fatia de 12/12
> seguem válidas como base — esta revalidação aplica os **deltas** provados
> em disco e na web. Nenhum asset de jogo foi criado/baixado por esta
> pesquisa; só inventário + conferência documental.
>
> Método (13/12/2026): **8 subagentes em background** (sessões
> `ses_d90638a8…` a `ses_d90638a2…`), um por fatia, com relatório próprio em
> [`_pesquisa-2026-12-13/`](_pesquisa-2026-12-13/01-inventario-local.md)
> (2.969 linhas no total). Fontes **primárias ao vivo** em EN/PT-BR/ES/DE
> (docs oficiais dos donos: Bevy/Khronos/WCAG/XAG/Steamworks/licenças dos
> detentores), rótulos **[EV]** (verificado na fonte+data) / **[NV]**
> (não verificado — não usar como fato).
>
> Skills: locais `create-game-assets`, `research`, `game-ui-ux` carregadas;
> catálogo remoto consultado com `npx skills find game assets|research|game ui|audio`
> e `npx skills use gamedev-skills/awesome-gamedev-agent-skills@create-game-assets`
> + `mattpocock/skills@research`. ⚠️ O skills.sh/Snyk sinaliza
> `create-game-assets` (risco médio) — usou-se a cópia local já instalada;
> **nada remoto foi instalado**.

## 1. O que mudou entre 12/12 (índice, 10:09) e 13/12 — o delta real

**Zero arquivos novos em 13/12** antes desta pesquisa
(`find assets -newermt 2026-12-13` vazio **[EV local, relatório 01]**).
Todo o delta ocorreu na **noite de 12/12 (17:46–18:29), após o fechamento
do índice**: 113 arquivos, incluindo a mescla do manifesto. Logo, o índice
de 12/12 estava certo na hora em que foi escrito — e está desatualizado
como foto do disco de 13/12.

Facto central corrigido **[EV local]**: `assets/manifest.json` tem
**267 entradas** (258 `final` + 9 `planejado`) e
`python3 scripts/ci/check_asset_manifest.py` → `PASS (entradas=267 erros=0)`
(reexecutado pelo coordenador em 13/12). Em 12/12 de manhã eram 1 entrada
e 165 órfãos. Com `--release`, o validador **reprova** pelos 9
`planejado` (lockups `planejado` + 2 de `tools/`). Os fragmentos antigos
seguem em `tools/originals/manifest-fragments/` como proveniência.

Disco hoje (fora de `not-created/`): **306 arquivos** — 206 PNG, **31 GLB**,
13 TTF, **7 OGG**, 3 KTX2, 10 SVG; **0** `.wav/.mp4/.webm/.blend` no repo.

## 2. Bloqueadores estruturais — estado em 13/12 (ordem de ataque)

1. **Manifesto: RESOLVIDO em disco, pendente no resto.** Mesclado e
   validado (267 PASS) — mas tudo segue **untracked** (`??` no git), os
   rótulos do manifesto divergem da numeração dos briefings em vários
   pontos (`prop_080…` ≠ briefing 080; personagens rotulados 030–034 são
   o elenco 070–074 — ver relatório 01 §5), e o cruzamento com
   `assets/REUSE.toml` (caminhos relativos, `CC0-1.0.txt`) tem divergências
   **[NV]** apontadas pelo relatório 04. Próximo passo: commit + corrigir
   rótulos/REUSE — não exige sim nem Blender.
2. **Âncora/`sim`: INALTERADA.** `crates/sim/src/lib.rs` local = **5 linhas**
   (placeholder); `origin/dev` = **4.161 linhas** (eram 3.764 em 12/12)
   **[EV local]**. O cliente **não referencia nenhum asset novo**
   (`grep glb|ogg|hanabi` em `crates/cliente/src` = 0 **[EV local]**).
   Trava integração de UI/telas, VFX, captura e qualquer loader.
3. **Ferramentas: BLOQUEADOR REMOVIDO.** Em 12/12 Blender/Inkscape eram
   ausentes; hoje **[EV local]**: `blender 5.2.4 LTS` (`/usr/bin/blender`),
   `inkscape 1.4.4`, `ffmpeg 8.1.4`. Isso destrava autoria — mas **não**
   criou rig/modelo final: os GLBs da noite são greybox (ver §3).
4. **Spikes 004–007: sem veredito arquivado.** `bevy_hanabi` 0.20.0 declara
   `bevy ^0.20` (MSRV 1.97.1) **[EV — relatório 02]**, superando o "[NV]
   compilação" de 12/12 em versão; compile in-tree segue **[NV]** até o
   spike rodar. Captura (006): 0 frames, 0 mp4/webm no repo. glTF-Validator
   limpo **não** implica carregável no Bevy (allowlist de extensões é
   separada — relatório 02, B1–B10).
5. **Downloads CC0: continuam não feitos** (0 zips no repo). Kenney
   (Nature/Industrial/Train/Watercraft CC0 **[EV — relatório 08]**),
   KayKit (Forest FREE + Character Animations **161 animações** **[EV]**),
   kkyqr (City 207 modelos ≤1.500 tri; Nature 65 **[EV]**), Poly Haven /
   ambientCG (CC0 **[EV]**) seguem disponíveis nas páginas dos detentores.
   Kenney Input Prompts mudou: **1.500 assets, v1.5a (carimbo 11 jul 2026)**
   **[EV — relatório 06]**; o subconjunto local (41 PNGs) segue parcial.
   Freesound p/ áudio exige conta do operador (`Login to download` **[EV]**).
6. **Gates jurídicos/design: inalterados.** Quaternius **por kit** (CC0 ou
   QAL; genérico "é CC0" superado **[EV — relatórios 04/08]**; QAL veda
   redistribuir assets como pacote público); Townsfolk policial = pago
   ($5.95) + IA declarada → **bloqueado como embarque** sem GO editorial
   **[EV]**; Mixamo/Unity Asset Store excluídos como fonte de bruto;
   Sonniss GDC **v2.0 (27/08/2026)** veda redistribuir como SFX/treinar IA
   **[EV — relatório 05]**; pulso musical 161–163 exige emenda ao GDD §13.4;
   encomendas (key art, murais, percussão BR) sem contrato/cessão escrita.
   Ressalva nova (06): saída estilo “no estilo de X” segue proibida — a
   skill `create-game-assets` reforça descrever forma/paleta/material.
7. **Testes com jogador/cegos: pendentes (zero placares).** Ícones
   019–021, prompts 018, tokens 024 (tabelas C1≡C2 a corrigir) e shader
   cônico de recarga 014/015 seguem sem nenhum registro novo **[EV local — 06]**.

## 3. Armadilha de leitura: arquivo greybox ≠ briefing criado

Os 31 GLBs da noite de 12/12 (988 B–42.464 B) são **1 mesh primitivo sem
material/textura/animação** (`mapas/`) ou cópias do mesmo template de rig
`RI-HUM-01` com 3 clipes `*_teste` (`personagens/`, gerado por
`tools/originals/gen_rig_hum01.py`) **[EV local — relatórios 01/08]**.
Prova: `guerreiro.glb` ≡ `pnj_defensor_milicia.glb` e
`campones.glb` ≡ `sudito_trabalhador.glb` (**SHA-256 idêntico**, 5 hashes
únicos em 7 arquivos). O manifesto os rotula `final`, mas como
**entregável de briefing** são **PARCIAL (greybox em arquivo)**, nunca
CRIADO. Idem os 7 `.ogg` (singletons de ~4–9 KB, `fonte_url: null`,
verificação `null` **[EV — relatório 05]**) e os 5 PNGs `vfx-*` (textura
de sprite ≠ sistema de partículas).

## 4. Tabela atualizada por fatia (13/12) — delta sobre o índice de 12/12

Fonte: relatório 01 §6 (parse de contêiner + hashes + `git status`;
recontagem semântica subitem a subitem dos 205 briefings **não** refeita —
viradas além das marcadas são **[NV]**). Listas itemizadas completas:
arquivos de fatia de 12/12 linkados na tabela.

| Fatia | IDs | Baseline 12/12 (criado/fora+parcial/não/bloq.) | Arquivos hoje atribuíveis | Delta 12/12→13/12 | Lista itemizada |
|---|---:|---|---|---|---|
| 001–009 fundações/spikes | 9 (73 subit.) | 25 / 11+14+2 / 15 / 6 | manifesto 267 PASS; lockups 12; KTX2 ×3 | 003 mínimo → CRIADO; resto inalterado | [001-009](001-009__nao-criados-fundacoes.md) |
| 010–024 fontes/UI núcleo | 15 (118 subit.) | 29 / 37 / 31 / 21 | 12 TTFs; 64 ícones; 41 prompts; 72 painéis* | +45 arquivos; **0 ID integral vira CRIADO** | [010-024](010-024__nao-criados-ui-fontes.md) |
| 030–051 rig/props P0 | 18 (133 linhas) | 0 / 2+7 / 78 / 46 | 20 GLB greybox (040–044); template rig | 20 linhas → PARCIAL; 0 CRIADO | [030-051](030-051__nao-criados-rig-props.md) |
| 055–079 VFX/funções | 22 | 0 / 1 / 12 / 9 | 5 PNG `vfx-*`; 5 GLB elenco-template | 10 IDs → PARCIAL; **075 = 0** | [055-079](055-079__nao-criados-vfx-funcoes.md) |
| 080–110 ambiente/props P1 | 27 (211 entr.) | 0 / 5 / 9 / 13 | 4 GLB genéricos | ≤4 IDs → PARCIAL greybox | [080-110](080-110__nao-criados-ambiente-props.md) |
| 120–131 variantes/PNJ/fauna | 12 (103 subit.) | 0 / 0 / 103 / 0* | 2 GLB cópias do rig | arquivos 0→2; **briefing segue 0/103** | [120-131](120-131__nao-criados-variantes-pnj-fauna.md) |
| 140–166 áudio/música | 25 (~176–182 arq.) | 0 / 0 / ~176–182 / 161–163 gate | 7 OGG singleton | **7 de ~180 (≈4%)**; WAV/vozes/beds/stems = 0 | [140-166](140-166__nao-criados-audio-musica.md) |
| 170–189 texturas/cartazes | 20 (23 subit.) | 0 / 0 / 9 / 11 IDs | 3 tex PNG + 3 KTX2 + 1 cartaz | ≤4 IDs → PARCIAL; sem conjunto PBR completo | [170-189](170-189__nao-criados-texturas-cartazes.md) |
| 200–218 UI telas | 19 | 0 / 4 / 10 / 5 | 2 banners (vitória/derrota)* | 200–201 → PARCIAL-arquivo; **telas no cliente = 0** | [200-218](200-218__nao-criados-ui-telas.md) |
| 220–239 vídeo | 20 | 0 / 0 / 2 (237,238) / 18 | 0 | **nenhum** | [220-239](220-239__nao-criados-video.md) |
| 240–257 distribuição/auditoria | 18 | 0 / 3 / 1 (257) / 14 | 0 derivados | **nenhum** | [240-257](240-257__nao-criados-distribuicao-auditoria.md) |

\* Banners de vitória/derrota vivem em `core/ui/paineis/` (contam em
010–024 por diretório) e são os briefings 200/201 — não somar em dobro.
**Total: nenhum dos 205 briefings virou CRIADO integral na virada**
(só o subitem mínimo do 003); tudo o mais constante ou PARCIAL-greybox.

## 5. Lista consolidada — o que continua NÃO CRIADO (entregável final)

Critério anti-duplicidade: insumo criado numa faixa conta uma única vez,
na faixa de origem. O detalhe arquivo a arquivo está nos arquivos de
fatia de 12/12 (links acima) + relatório 01 §§4–5; aqui, o mapa completo
por categoria:

- **Fundações/spikes (001–009):** vereditos arquivados dos spikes 004–006;
  merge/commit do manifesto e correção dos rótulos divergentes; calibração
  KTX2×PNG-embutido (007) provada em engine; licença CC0 do fragmento 018
  corrigida (MIT×CC0).
- **Fontes/UI núcleo (010–024):** componentes 013 que faltam como arte
  (slider, checkbox×6, radio×6, scrollbar, tooltip, toast, campo de texto,
  grade 24/32/44 px); shader cônico de recarga 014 + anel paramétrico 015;
  matriz de remapeamento de controles 018/210 (arte de prompt existe,
  comportamento não); testes cegos 019/020/021/024 (zero placares);
  exports de prompts em 24/32/48 px. Fontes vendorizadas existem, mas
  **Archivo, Archivo Black e Bebas Neue seguem ausentes**; auditoria de
  glifos pt-BR/DE: núcleo completo, **`↑↓←→` ausentes em Noto Sans,
  Oswald e Atkinson** (só Anton/Noto Sans Mono os têm) **[EV — relatório 03]**;
  Bebas Neue confirmada **OFL-1.1** (sai do [NV]; falta só o `cmap` do
  arquivo concreto).
- **Rig/personagens (030–051 + 070–079 + 120–131):** rig `RI-HUM-01`
  **final** (hoje só template greybox c/ clipes de teste); biblioteca de
  clipes comum (031) e originais (033: `cough_recoil`, propaganda, coleta…)
  = 0; retarget KayKit **[NV]**; quadrúpede 032 e facial 035 = 0; 6
  silhuetas de função **distintas** (070–074 são cópias do mesmo rig;
  **075 Aliança Mercantil = 0 arquivos**); variantes Corporação, PNJ
  completos e **fauna inteira** (127–128) = 0 entregável.
- **Props P0 (040–051):** barricada/ponte/alavancas/placas/marcador têm
  greybox, não modelo final; coleta completa (045–048), 3 Nós (049) na
  forma final, armadilha (050) e bandeiras (051) = sem arquivo próprio final.
- **VFX (055–066):** sistemas de partículas/efeitos (hoje só 5 PNGs
  estáticos); spike Hanabi compilado in-tree pendente.
- **Ambiente (080–110):** terreno/talude/águas/céu, cidade, industrial,
  Delta completos = 0 final; **GERAR (nenhum kit cobre)**: aqueduto
  completo (102–105), mangue-vermelho c/ raízes-zanca (089), 3 Nós da
  Ilha Central na forma final, barca de carga (107) **[EV — relatório 08]**.
- **Áudio/música (140–166):** catálogo completo (~176–182 arquivos) —
  hoje 7 singletons não auditados; WAV masters fora do pacote = 0;
  vozes/foley pt-BR (150–151), beds por ilha (152–155), stems/música
  (160–166) = 0; **gate 161–163** (emenda GDD §13.4) intacto; Freesound
  exige conta; loudnorm/EBU R128 ≠ teto do projeto (≤−1 dBTP) **[EV — 05]**.
- **Texturas/cartazes/2D (170–189):** conjuntos PBR completos
  (diffuse+`nor_gl`+roughness coerentes por superfície) — hoje 3 mapas
  soltos 512² (+KTX2); cartazes COM/CORP ×3 estados, murais ×3, key art,
  concepts, retratos = 0.
- **Telas (200–218):** máquina de telas inteira (título→lobby→embarque→
  pause/settings→pós-partida/replay/créditos) = 0 no cliente; 10
  NAO-CRIADO + 5 BLOQUEADO (rede/formato/portabilidade) + 4 PARCIAL só-texto.
- **Vídeo (220–239):** tudo — 0 mp4/webm/gif; sequências in-engine,
  trailer 60–90 s, teasers, devlogs, export de replay = bloqueados por
  gameplay capturável + key art + áudio inexistentes. Correções 13/12
  **[EV — relatório 07]**: microtrailer Steam é **auto-gerado** (6×1 s)
  e não personalizável; Shortcut = **256×256** (não 512²); Discord
  invite-bg 1920×1080 obrigatório (era [NV]).
- **Distribuição (240–257):** cápsulas Steam (462×174…Hero 3840×1240
  reconfirmados **[EV]**), covers itch/GitHub, banners sociais, press kit,
  derivados de loja = 0; `COPYRIGHT.txt` (257) segue desatualizado **[NV
  reabrir]**.

## 6. Divergências web 13/12 vs. síntese de 12/12 (por relatório)

- **02 (Bevy/glTF):** Hanabi 0.20.0 já declara `^0.20` [EV]; Atmosphere+
  VolumetricFog juntas = “untested” na fonte pinada; KTX2/WebP avulsos ≠
  sintaxe de extensão glTF (não suportada); Blender 5.2 exporta **dois**
  tokens meshopt (`EXT_`/`KHR_`) — desligar ambos.
- **03 (PT-BR):** Bebas Neue = OFL-1.1 [EV]; `unicode-range` web ≠ `cmap`
  local; XAG migrou p/ `docs.xbox.com/pt-BR/…`; **Maracatu Nação →
  UNESCO em 02/12/2026** (pós-síntese) [EV]; Congada sob título vigente
  “Saberes do Rosário…” (registrado 17/06/2025).
- **04 (licenças):** sem mudança material; Poly Pizza = licença **por
  modelo** (Cat = CC BY 3.0); exceção CC0 do Game-Icons.net verificada em
  `salmon`; Townsfolk: $5.95/$3.57 até 2/jan, Policial na 1.1, IA declarada.
- **05 (áudio):** Sonniss GDC **v2.0 (27/08/2026)**; Musopen **não**
  garante domínio público por catálogo; Freesound ganhou painel GenAI
  (jul/2026); defaults `loudnorm` (I=−24/TP=−2) ≠ teto do projeto.
- **06 (UI):** Kenney Input Prompts **v1.5a/1.500 assets**; antiga URL do
  MDN de favicons = **404** (autoridade viva = elemento `<link>` + ogp.me);
  “grande” WCAG (≈24 px) ≠ “grande” XAG (36/52 px) — declarar a régua;
  XAG 102 exige 3:1 p/ texto **inativo** (WCAG isenta) — vale o mais estrito.
- **07 (vídeo/lojas):** ver §5 (microtrailer, shortcut 256², invite-bg).
- **08 (3D):** KayKit Character Animations = **161 animações** na página
  atual; Quaternius Universal Base CC0 mas ~13k tri **> teto de 10k**;
  slug Kenney Industrial = `city-kit-industrial` (`city-industrial` = 404).

## 7. Arquivos desta revalidação (13/12/2026)

Relatórios dos 8 subagentes (fonte primária por afirmação, [EV]/[NV]):

- [01-inventario-local.md](_pesquisa-2026-12-13/01-inventario-local.md) — disco, manifesto, deltas por fatia (§6 = tabela da §4 acima)
- [02-web-en-bevy-gltf.md](_pesquisa-2026-12-13/02-web-en-bevy-gltf.md) — Bevy 0.20.1/glTF/Hanabi/áudio/fontes
- [03-web-ptbr-fontes-cultura.md](_pesquisa-2026-12-13/03-web-ptbr-fontes-cultura.md) — fontes OFL pt-BR, WCAG/XAG pt-BR, cultura viva (Iphan/MinC)
- [04-licencas-proveniencia.md](_pesquisa-2026-12-13/04-licencas-proveniencia.md) — licenças por detentor, SPDX/REUSE
- [05-audio-musica.md](_pesquisa-2026-12-13/05-audio-musica.md) — Freesound/Commons/FMA/Incompetech/BBC/Sonniss, EBU R128
- [06-ui-acessibilidade-multilingue.md](_pesquisa-2026-12-13/06-ui-acessibilidade-multilingue.md) — WCAG 2.2 + XAG 101–104 EN/PT/ES/DE, Bevy UI
- [07-video-distribuicao.md](_pesquisa-2026-12-13/07-video-distribuicao.md) — Steam/itch/GitHub/Discord/YouTube/Twitch, FFmpeg/Hyperframes
- [08-3d-personagens-ambiente.md](_pesquisa-2026-12-13/08-3d-personagens-ambiente.md) — Kenney/KayKit/kkyqr/Quaternius/Poly Pizza, Blender 5.2

Listas itemizadas de 12/12 (base, com deltas aplicados pelas §§3–5):
[001-009](001-009__nao-criados-fundacoes.md) ·
[010-024](010-024__nao-criados-ui-fontes.md) ·
[030-051](030-051__nao-criados-rig-props.md) ·
[055-079](055-079__nao-criados-vfx-funcoes.md) ·
[080-110](080-110__nao-criados-ambiente-props.md) ·
[120-131](120-131__nao-criados-variantes-pnj-fauna.md) ·
[140-166](140-166__nao-criados-audio-musica.md) ·
[170-189](170-189__nao-criados-texturas-cartazes.md) ·
[200-218](200-218__nao-criados-ui-telas.md) ·
[220-239](220-239__nao-criados-video.md) ·
[240-257](240-257__nao-criados-distribuicao-auditoria.md)

Síntese-mãe anterior: `docs/research/2026-12-12-assets-insurgencia.md`
(briefings 001–257 em `docs/research/briefings-assets-2026-12-12/`).

## 8. [NV] consolidado (não canonizar sem resolver)

1. Reconciliação da âncora `sim` 5×4.161 linhas — pré-requisito de
   qualquer prova em-runtime (assets no cliente = 0 por grep **[EV local]**).
2. Qualidade visual/técnica dos greybox da noite (tris reais, loudness,
   legibilidade 16/24 px) — só contêiner/hash foram parseados.
3. Mapa fragmento→manifesto (deduplicações exatas), runs dos spikes em
   build/headless, paridade XAG 102–104 em PT/ES/DE (só 101 lido nas 3).
4. Enquadramento Remotion Free License **[NV]**; preço/cláusula
   Incompetech Standard/Jamendo **[NV]**; offline Twitch e px finos de
   banner restantes **[NV]** (ver relatório 07).
5. `COPYRIGHT.txt:14` (257) — status **[NV]** nesta revalidação.

*Fim do índice 13/12/2026. Próximo passo executável (sem sim/Blender):
commit do bloco `assets/` + correção de rótulos do manifesto e do
`REUSE.toml`, e arquivar os vereditos dos spikes 004–007.*
