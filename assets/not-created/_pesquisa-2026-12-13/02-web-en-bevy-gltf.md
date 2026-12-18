# Pesquisa web (EN, fontes primárias) — Bevy 0.20.1, glTF, áudio, fontes, LOD e céu

> **Escopo:** re-verificação ao vivo, em 13/12/2026, das decisões §§0.3, 11 e 13 de
> `docs/research/2026-12-12-assets-insurgencia.md` (“a síntese de 12/12”), restrita a
> fontes primárias em inglês: documentação versionada em docs.rs/docs.bevy.org,
> repositórios oficiais (Khronos, Blender, bevy_hanabi) e a especificação (*spec*,
> conjunto normativo de regras do formato) glTF 2.0.1 da Khronos. Nenhum blog foi
> usado como prova. Nenhum asset foi baixado; nenhum outro arquivo foi editado.
> **Rótulos:** **[EV]** = verificado na fonte primária na data de acesso 13/12/2026 ·
> **[NV]** = não verificado — não usar como fato. Toda afirmação factual traz URL e
> data de acesso. Termos em inglês são glossados (explicados em PT-BR) na 1ª ocorrência.

> **Leitura de método (o que “suportado” quer dizer aqui):** uma *feature* (funcionalidade
> opcional ativável em tempo de compilação, via `Cargo.toml`) ligada muda o que o
> *loader* (carregador de arquivos em runtime) aceita; o *pin* `=0.20.1` (versão exata
> travada em `crates/cliente/Cargo.toml`) é a única versão que importa — página “latest”
> só vale quando a fonte interna aponta para código-fonte `0.20.1`. Um *spike*
> (experimento curto e descartável para provar viabilidade) continua necessário
> sempre que a doc prova a API, mas não prova o comportamento dentro da árvore
> do Insurgência — nesses casos o rótulo é **[NV]** mesmo com a API **[EV]**.

---

## 1. `bevy_gltf` 0.20.1 — extensões e texturas dentro do GLB **[EV]**

glTF (GL Transmission Format — formato de transmissão de cenas 3D); GLB é o contêiner
binário único do glTF. A página do crate `bevy_gltf` **0.20.1** publica a tabela
“Supported KHR Extensions” (extensões ratificadas pela Khronos que o *loader* lê):

| Extensão glTF | Suporte na 0.20.1 | Leitura prática |
|---|---|---|
| `KHR_draco_mesh_compression` (compressão de malha via codec Draco, da Google) | ❌ | Arquivo Draco **não carrega** |
| `EXT_meshopt_compression` (compressão de buffers via meshoptimizer) | ❌ | Arquivo meshopt **não carrega** |
| `KHR_mesh_quantization` (quantização de atributos de vértice p/ tipos menores) | ❌ | Malha quantizada **não carrega** |
| `EXT_mesh_gpu_instancing` (instanciamento na GPU declarado no arquivo) | ❌ | Instanciamento via glTF **não carrega** |
| `KHR_texture_basisu` (textura Basis Universal/KTX2 via extensão) | ❌\* | Sintaxe da extensão **não carrega** |
| `EXT_texture_webp` (textura WebP via extensão) | ❌\* | Sintaxe da extensão **não carrega** |
| `KHR_texture_transform` | ✅\*\* | Só em `base_color_texture` (\*\*) |
| `KHR_lights_punctual`, `KHR_materials_unlit`, `KHR_materials_ior`, `KHR_materials_emissive_strength`, `KHR_materials_volume` | ✅ | Base utilizável |
| `KHR_materials_anisotropy` / `clearcoat` / `specular` / `transmission` | ✅ condicionais | Exigem *features* PBR (`pbr_anisotropy_texture` etc.) |
| `KHR_animation_pointer`, `KHR_gaussian_splatting`, `KHR_interactivity`, `KHR_materials_dispersion`, `KHR_materials_iridescence`, `KHR_materials_sheen`, `KHR_materials_variants`, `KHR_node_*`, `KHR_xmp_json_ld` | ❌ | Fora do pacote |

Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/

A nota de rodapé da própria tabela é a precisão que importa (**[EV]**, mesma URL):

> “\*Bevy supports ktx2 and webp formats but doesn't support the extension's syntax”
> — ou seja: **os formatos KTX2 e WebP como imagens avulsas têm *loader*; a sintaxe
> das extensões glTF que os embute num GLB, não.** E “\*\*`KHR_texture_transform` is
> only supported on `base_color_texture`”, com issues #19104 e #15310 do repo Bevy
> citadas como referência. Acesso 13/12/2026 [EV]: mesma URL acima.

Corroboração no *loader* de imagens: `bevy_image` 0.20.1 define `ImageFormat` com
variantes `Png`, `Jpeg`, `Ktx2` e `WebP`, cada uma atrás da sua *feature*
(`png`, `jpeg`, `ktx2`, `webp`) — o enum completo tem 16 variantes e **nenhuma
variante SVG** (relevante p/ a decisão “SVG é fonte de autoria, runtime rasteriza”
da síntese §0.3: nenhum *loader* de imagem SVG aparece neste enum **[EV]**;
a existência de algum *loader* SVG dedicado fora de `bevy_image` **não foi
re-verificada neste passe [NV]**).
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_image/0.20.1/bevy_image/enum.ImageFormat.html

**Status vs síntese 12/12 (§0.3 “Modelo 3D” e §11.2, passo 6): MANTIDO, com precisão.**
Sigue obrigatório GLB sem Draco/meshopt/quantização/`EXT_mesh_gpu_instancing` e sem
textura via extensão. A precisão nova é a distinção formato avulso × sintaxe de
extensão (KTX2/WebP) — ver §9, divergência D3.

### 1.1 O que a especificação Khronos diz (e por que PNG/JPEG embutidos são o piso) **[EV]**

A especificação glTF **2.0.1** (2021-10-11, registro Khronos) normatiza imagens embutidas
somente em PNG/JPEG: a seção de imagens (§3.8.3) afirma que “*The glTF 2.0 Specification
supports only image resources stored in PNG and JPEG image formats*”, e onde um formato
desconhecido só entra “*unless explicitly enabled by extensions*”.
Fonte (acesso 13/12/2026) [EV]: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#images

A seção de extensões (§3.12) exige: toda extensão necessária p/ carregar/renderizar
deve constar em `extensionsRequired`, subconjunto de `extensionsUsed`.
Fonte (acesso 13/12/2026) [EV]: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#specifying-extensions

Logo um GLB “válido” com Draco em `extensionsRequired` é um arquivo conforme que um
*loader* sem a extensão deve recusar — validade no validador ≠ carregável no Bevy
(ver §7). **[EV]** (consequência direta das duas seções acima).

### 1.2 O que o exportador do Blender consegue emitir (manual 5.2 LTS) **[EV]**

O manual glTF 2.0 do Blender **5.2 LTS** lista em **Export** (emissão) as extensões
`KHR_draco_mesh_compression`, `EXT_meshopt_compression` **e** `KHR_meshopt_compression`
(duas grafias do meshopt), além de seções próprias “Draco Compression” (nível e
quantizações de posição/normal/UV/cor) e “Meshopt Compression” (escolha entre a
extensão `EXT_` e a `KHR_`).
Fonte (acesso 13/12/2026) [EV]: https://docs.blender.org/manual/en/5.2/addons/scene_gltf2.html

**Status vs síntese: MANTIDO com acréscimo.** “Exportar com tudo desligado” continua
sendo a instrução operacional correta; o acréscimo é que há **dois tokens meshopt**
p/ desligar — e a tabela do Bevy (§1) só lista `EXT_meshopt_compression` como ❌,
sem listar `KHR_meshopt_compression` sequer, o que se lê como não suportado
(presunção conservadora; o status normativo da `KHR_` no registro Khronos **não foi
verificado neste passe [NV]**). Ver divergência D4 em §9.

---

## 2. Partículas: `bevy_hanabi` 0.20.x × pin `=0.20.1` — **[NV] superado em versão [EV]**

Hanabi é um sistema de partículas em GPU (*GPU particle system* — simulação em
*compute shaders*, shaders de computação na GPU) de terceiros, licenciado sob
MIT OR Apache-2.0. A página do crate no crates.io (acesso 13/12/2026) [EV] mostra:

- versão publicada **`bevy_hanabi` 0.20.0** (2026-11-01) [EV];
- dependência normal **`bevy ^0.20`** e **`wgpu ^30`** [EV];
- MSRV (versão mínima do Rust) **1.97.1** [EV];
- README embutido: “Add the dependency `bevy_hanabi = "0.20"`”, badges
  “Bevy tracking v0.20” e tabela de compatibilidade `bevy_hanabi 0.20 ↔ bevy 0.20`
  [EV]. Fonte (acesso 13/12/2026): https://crates.io/crates/bevy_hanabi e o
  README do repositório oficial https://github.com/djeedai/bevy_hanabi

O *changelog* (registro de mudanças) upstream confirma a migração: “0.20.0 —
*This version is compatible with Bevy 0.20*”, “Migrated to Bevy 0.20 and wgpu 30”,
com shaders gerados migrados para **WESL** (linguagem de shaders do Bevy 0.20;
código customizado em WGSL/`naga_oil` de versões ≤0.19 precisa ser reescrito, e o
módulo comum mudou de `bevy_hanabi::vfx_common` para `bevy_hanabi::render::vfx_common`).
Fonte (acesso 13/12/2026) [EV]: https://github.com/djeedai/bevy_hanabi/blob/main/CHANGELOG.md

Ressalvas honestas, nas duas direções:

1. **docs.rs falhou ao gerar a documentação da 0.20.0** (“docs.rs failed to build
   bevy_hanabi-0.20.0”, última build boa = 0.19.0) — falha de documentação hospedada,
   não evidência de falha do crate; mas significa que **não há rustdoc 0.20.0
   consultável** e a API deve ser lida no fonte/README. [EV]
   Fonte (acesso 13/12/2026): https://docs.rs/crate/bevy_hanabi/0.20.0
2. Compatibilidade declarada `^0.20` **admite** `0.20.1` pela semântica do Cargo,
   mas **compilar e rodar dentro da árvore do Insurgência** (com o pin exato, o
   `clippy -D warnings` e as convenções do repo) **continua [NV] até o spike** —
   inclusive porque o Hanabi traz `anyhow` como dependência normal [EV, tabela de
   dependências em https://crates.io/crates/bevy_hanabi], o que exige leitura das
   regras locais do projeto antes de adotar. O efeito prático é o mesmo da síntese:
   `bevy_hanabi` 0.20 **ou** partículas em CPU via `Mesh3d`, decidido por spike.

**Status vs síntese (§0.3 “Partículas” e §13 item 3): MUDOU o estado da evidência.**
Era “[NV] compilação contra pin `=0.20.1`”; hoje a compatibilidade de versão está
**[EV]** (release de 01/11/2026, portanto anterior à síntese de 12/12 — a síntese
ficou desatualizada neste ponto, sem que a engine tivesse mudado). Ver D1 em §9.

---

## 3. Áudio: `bevy_audio` 0.20.1 — OGG Vorbis por *default* **[EV]**

O *loader* `AudioLoader` 0.20.1 documenta textualmente: “*The feature `bevy/vorbis`
enables loading from `.ogg` files and is enabled by default. Other file extensions
can be loaded from with additional features: `.mp3` with `bevy/mp3`, `.flac` with
`bevy/flac` or `bevy/symphonia-flac`, `.wav` with `bevy/wav` or `bevy/symphonia-wav`.
The `bevy/audio-all-formats` feature collection will enable all supported audio
formats.*” (formato Vorbis = codec de áudio do contêiner Ogg).
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html

O fonte confirma por *feature flags* condicionais na lista de extensões (`mp3` sob
`mp3`; `flac` sob `flac|symphonia-flac`; `wav` sob `wav|symphonia-wav`;
`oga/ogg/spx` sob `vorbis|symphonia-vorbis`) e adverte que decodificar formato sem
a *feature* ligada **entra em pânico** (*panic* — aborta com `UnrecognizedFormat`)
na decodificação via `rodio`.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_audio/0.20.1/src/bevy_audio/audio_source.rs.html

No cliente do Insurgência, `bevy = { version = "=0.20.1", features = ["3d", "ui"] }`
**sem** `default-features = false` — logo os *defaults* do crate `bevy` estão ligados,
conforme a síntese já registrava. **[EV local, leitura de `crates/cliente/Cargo.toml:8`
em 13/12/2026]**. Se o runtime de fato decodifica `.ogg` nesta árvore é fato de
runtime que só um spike em-engine prova — **[NV]** até lá (a doc prova o *default*,
não a execução local).

**Status vs síntese (§0.3 “Áudio” e §5): MANTIDO integralmente.** Entrega em OGG
Vorbis (`.ogg`), *master* WAV fora do pacote; WAV/MP3/FLAC embarcado só com mudança
de *features* no `Cargo.toml` — que é decisão de engenharia, não de asset.

---

## 4. Fontes: `bevy_text` 0.20.1 — `FontLoader` só `ttf`/`otf` **[EV]**; variável segue **[NV]**

O fonte do `FontLoader` 0.20.1 é curto e literal: `load` lê os bytes e chama
`Font::from_bytes`, com erro tipado `FontLoaderError::Content` (“Failed to parse
font.”); e `fn extensions(&self) -> &[&str] { &["ttf", "otf"] }` — **somente**
TrueType/OpenType, sem `.ttc` (coleção) nem `.woff2`.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_text/0.20.1/src/bevy_text/font_loader.rs.html

O tipo `Font` documenta a unidade de trabalho: “*Bevy currently loads a single font
face as a single `Font` asset*” — uma *face* (peso/estilo concreto, ex.: semibold
itálico) por asset, distinta da *família*.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_text/0.20.1/bevy_text/struct.Font.html

**Status vs síntese (§0.3 “Fonte”, §7.1, §13 item 2): MANTIDO.** Segue obrigatório
entregar *faces* estáticas `.ttf`/`.otf` por peso (Noto 600/700/800, Oswald
500/600/700 etc. como arquivos separados). Fontes variáveis (eixos de peso/largura
num único arquivo) e coleções `.ttc` **continuam [NV]** — o *loader* as trataria
como `ttf` por extensão, mas nada na doc 0.20.1 prova suporte a eixos variáveis;
`.ttc` nem passa no filtro de extensão. Não prometer nenhum dos dois sem spike.

---

## 5. LOD manual: `VisibilityRange` 0.20.1 (HLOD) **[EV]** — automático em cena glTF segue **[NV]**

*LOD* (level of detail — nível de detalhe) no Bevy 0.20.1 chama-se `VisibilityRange`
(“*hierarchical level of detail*”, HLOD): componente que renderiza a entidade só
numa faixa de distância da câmera, com *margens* (`start_margin`/`end_margin`) de
transição gradual por *dithering* (trama/pontilhado temporal que evita o “pulo”
visual entre níveis). A doc 0.20.1 é explícita em dois pontos operacionais:

- “*you must place the `VisibilityRange` component on each entity you want to be
  part of a LOD group, as `VisibilityRange` isn't automatically propagated down
  to children*” — **não propaga para filhos**; e
- com *crossfade* (transição cruzada), o `end_margin` de um nível deve coincidir
  com o `start_margin` do seguinte; `use_aabb: true` (usar o centro da caixa
  envolvente AABB — axis-aligned bounding box) é desaconselhado com *crossfade*
  porque LODs distintos têm AABBs distintas e quebram o alinhamento exato.

Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_camera/0.20.1/bevy_camera/visibility/struct.VisibilityRange.html

**Status vs síntese (§2.1 rig/LOD e §13 item 2): MANTIDO, com a API agora [EV].**
A existência e a semântica do componente na versão pinada estão provadas; o que
segue **[NV]** é a pergunta original da síntese — se/w como `VisibilityRange`
chega a entidades vindas de uma cena glTF sem montagem manual em código. Consequência
prática inalterada: LOD0/LOD1/impostor do `RI-HUM-01` e do ambiente são **montagem
manual por entidade**, nunca herança automática do arquivo.

---

## 6. Céu e neblina: `Atmosphere`, `DistanceFog`, `VolumetricFog` na 0.20.1 **[EV]** — combinação segue **[NV]**

### 6.1 `Atmosphere` (céu procedural) — componente em `bevy_light` na 0.20.1 **[EV]**

Na 0.20.1 o componente `Atmosphere` vive em `bevy_light::atmosphere` (não mais
sob o caminho que as docs “latest” antigas sugeriam — a URL `bevy_pbr/struct.Atmosphere`
retorna 404 nesta versão). Ele descreve **um planeta**: raios interno/externo em
metros, `ground_albedo` (cor média do solo p/ *multiscattering*) e um *handle*
(referência a asset) de `ScatteringMedium`. O `GlobalTransform` da entidade é o
centro do planeta; a escala nesse transform **re-escala o planeta** no mundo; sem
transform manual, o sistema o coloca um raio abaixo da origem. Cada câmera com
`AtmosphereSettings` usa a atmosfera mais próxima.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_light/0.20.1/bevy_light/atmosphere/struct.Atmosphere.html

O *plugin* (módulo do `bevy_pbr`) implementa o espalhamento atmosférico de
Hillaire (2020): funciona como *skybox* procedural (céu gerado por código) com
hora do dia dinâmica e luzes direcionais múltiplas, aplicado como
pós-processamento sobre o céu existente; exige entidade com `Atmosphere` +
`GlobalTransform` e `AtmosphereSettings` por câmera 3D. Duas advertências do
próprio fonte 0.20.1: em plataformas web o resultado difere levemente (média
simples em vez de *blending* completo), e — item seguinte — a combinação com a
neblina volumétrica é declarada não testada.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_pbr/0.20.1/src/bevy_pbr/atmosphere/mod.rs.html (linhas 1–33 do fonte)

### 6.2 `DistanceFog` — neblina por distância, tipos de *falloff* **[EV]**

*Fog* (neblina) por distância: componente na câmera que mistura objetos distantes
na cor da neblina, com quatro *falloffs* (curvas de intensidade × distância):
`Linear`, `Exponential`, `ExponentialSquared` e `Atmospheric` — esta última com
extinção e *inscattering* por canal de cor. Afeta malhas via `StandardMaterial`
(desligável por material via `fog_enabled`).
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.DistanceFog.html

### 6.3 `VolumetricFog` — neblina volumétrica, mais lenta, e a combinação não testada **[EV-doc, NV-runtime]**

A neblina volumétrica (`VolumetricFogPlugin`, `bevy_pbr` 0.20.1) é descrita pelo
próprio módulo como uma forma “*more physically-accurate, but slower*” que a
neblina por distância, com feixes de luz (*light shafts*) de direcionais com
mapa de sombras; o custo escala com o número de luzes direcionais volumétricas.
Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_pbr/0.20.1/src/bevy_pbr/volumetric_fog/mod.rs.html

E o fonte da atmosfera 0.20.1, linhas 26–29, diz na íntegra:

> “*Given how similar it is to `crate::volumetric_fog`, it might be expected that
> these two modules would work together well. However for now using both at
> once is untested, and might not be physically accurate.*”

Fonte (acesso 13/12/2026) [EV]: https://docs.rs/bevy_pbr/0.20.1/src/bevy_pbr/atmosphere/mod.rs.html

**Status vs síntese (§1.1 “`Atmosphere`+`DistanceFog`/`VolumetricFog` (zero MB)”):
MANTIDO na existência das três APIs; PRECISÃO NOVA na combinação.** A síntese
listava atmosfera + volumétrica como solução conjunta de código sem ressalva;
a doc pinada declara a combinação **não testada** — logo, combiná-las é **[NV]**
até spike visual, e cada uma isolada (em escala de planeta, com atenção à escala
do transform no caso da atmosfera) é o caminho provado em nível de API. Ver D2.

---

## 7. Validação: glTF-Validator (Khronos) — válido ≠ carregável **[EV]**

*Validator* (validador) oficial da Khronos, repositório sob **Apache-2.0**:
valida contra a especificação glTF 2.0, emite relatório JSON com issues e
estatísticas, e sai com código não-zero se houver ao menos um erro (uso em CI).
A lista “Extensions validation” do README inclui `EXT_texture_webp`,
`KHR_mesh_quantization`, `KHR_texture_transform`, materiais e nós — e **não
inclui** Draco, meshopt nem Basisu/KTX2.
Fonte (acesso 13/12/2026) [EV]: https://github.com/KhronosGroup/glTF-Validator

**Status vs síntese (§11.1–§11.2): MANTIDO e reforçado.** A ordem fail-closed
(“registro no manifesto → … → glTF-Validator → allowlist de extensões → … →
smoke no cliente”) está correta exatamente porque o validador prova conformidade
com a spec, e a allowlist (§1) prova carregabilidade no `bevy_gltf` pinado: um GLB
Draco pode passar no validador e morrer no *loader*. As duas etapas não se substituem.

---

## 8. Implicação prática — o que segue NÃO-CRIADO / BLOQUEADO pelo pin `=0.20.1`

“Bloqueado” aqui = nenhum arquivo desse tipo entra no pacote sem reexportação,
mudança de *feature* ou spike aprovado; “não-criado” = a categoria permanece
vazia no repo até a condição sair. Nada abaixo foi criado por esta pesquisa.

| # | Asset / categoria | Estado em 13/12/2026 | Condição p/ desbloquear |
|---|---|---|---|
| B1 | Qualquer GLB (ambiente §1, personagens/`RI-HUM-01` §2, props §3 da síntese) com `KHR_draco_mesh_compression`, `EXT_meshopt_compression`, `KHR_meshopt_compression`, `KHR_mesh_quantization` ou `EXT_mesh_gpu_instancing` em `extensionsRequired` | **BLOQUEADO [EV]** — tabela ❌ em `bevy_gltf` 0.20.1 (§1) + §3.12 da spec | Reexportar do Blender com Draco **e** Meshopt desligados, malha sem quantização (§1.2); revalidar (§7) |
| B2 | GLB com textura via `KHR_texture_basisu` ou `EXT_texture_webp` (KTX2/WebP **dentro** do arquivo) | **BLOQUEADO [EV]** — ❌\* na tabela; sintaxe da extensão não suportada (§1) | Embutir PNG/JPEG (único formato do núcleo da spec, §1.1); KTX2/WebP avulsos são *outra* decisão (B3) |
| B3 | Texturas KTX2/WebP **avulsas** no pacote (orçamento “PNG→KTX2” §11.3 da síntese) | **NÃO-CRIADO [NV]** — o enum `ImageFormat` tem `Ktx2`/`WebP` sob *features* [EV], mas se o *build* pinado as habilita não foi provado em runtime | Spike de *loader* no cliente pinado; até lá, PNG/JPEG |
| B4 | Áudio WAV/MP3/FLAC **embarcado** como entrega de runtime | **BLOQUEADO [EV]** — *features* extras; formato sem *feature* causa *panic* na decodificação (§3) | Entregar OGG Vorbis (`.ogg`); WAV só como *master* fora do pacote — ou mudança explícita de *features* no `Cargo.toml` |
| B5 | Fontes variáveis (eixos) e coleções `.ttc` num arquivo só (§7.1 da síntese) | **BLOQUEADO/NÃO-CRIADO [EV/NV]** — `FontLoader` aceita só `ttf`/`otf` [EV]; suporte a variável **[NV]** (§4) | Entregar cada *face* estática em arquivo próprio (uma *face* por asset `Font` [EV]) |
| B6 | LOD automático herdado de cena glTF (p. ex. níveis vindos no arquivo) | **BLOQUEADO como automático [EV/NV]** — `VisibilityRange` existe [EV] mas não propaga a filhos e exige montagem por entidade [EV]; integração com cena glTF **[NV]** (§5) | Montar LOD0/LOD1/impostor em código, com margens coincidentes |
| B7 | Partículas GPU via `bevy_hanabi` (efeitos §4 da síntese) | **NÃO-CRIADO, destravável [EV-versão / NV-in-tree]** — `bevy_hanabi` 0.20.0 declara `bevy ^0.20` [EV], mas compilar/rodar na árvore pinada é **[NV]** (§2) | Spike de compilação+visual; shaders custom em WESL (≤0.19 quebram [EV]). *Fallback*: CPU via `Mesh3d` |
| B8 | Céu combinando `Atmosphere` + neblina volumétrica na mesma cena (§1.1 da síntese) | **BLOQUEADO até spike [EV-doc/NV]** — upstream declara a combinação “untested” na 0.20.1 (§6.3) | Usar uma de cada vez (ou `DistanceFog`, provada em API [EV]); combinação só com spike visual aprovado |
| B9 | Vídeo com *playback* dentro do cliente (§9 da síntese) | **FORA — mantido [NV neste passe]** — nenhum *loader*/módulo de vídeo foi re-verificado na 0.20.1 neste escopo; a decisão de 12/12 (“vídeo é produto de captura offline”) não é alterada por evidência nova | Reabrir só com pesquisa própria em versões pinadas de crates de vídeo |
| B10 | Ícones/UI em SVG **em runtime** (§0.3/§7 da síntese) | **MANTIDO como autoria [EV-parcial/NV]** — `ImageFormat` 0.20.1 não tem variante SVG [EV]; *loader* SVG dedicado não re-verificado **[NV]** (§1) | Runtime = PNG rasterizado offline (decisão inalterada) |

Nada na lista §13 da síntese foi resolvido por esta pesquisa além de B7 (versão
do Hanabi) e da confirmação de API em B6/B8: eventos de clipe de animação,
sampler/repeat, subsets de fonte, empacotamento por canal e os inventários
arquivo a arquivo **seguem [NV]** exatamente como estavam.

---

## 9. Divergências em relação à síntese de 12/12

**D1 — `bevy_hanabi`: o “[NV] de compilação” da síntese está superado (síntese desatualizada, engine inalterada).**
A síntese (§0.3) marcava a compilação contra o pin `=0.20.1` como **[NV]**.
Em 13/12/2026, a compatibilidade de versão é **[EV]**: `bevy_hanabi` 0.20.0
(publicado 2026-11-01, portanto *antes* da síntese) declara `bevy ^0.20`,
tabela `0.20 ↔ 0.20` e migração p/ Bevy 0.20/wgpu 30 com MSRV 1.97.1
(§2). O que **permanece [NV]** é compilar/rodar na árvore do Insurgência —
a divergência é de estado da evidência, não de fronteira técnica: B7 sai de
“bloqueado por dúvida de versão” para “bloqueado só até o spike”.

**D2 — `Atmosphere` + `VolumetricFog` juntas: ressalva que a síntese não tinha.**
A síntese (§1.1) prescreveu “`Atmosphere`+`DistanceFog`/`VolumetricFog` Bevy 0.20
(zero MB)” como solução de código única. O fonte pinado 0.20.1 declara o uso
conjunto atmosfera+volumétrica **“untested, and might not be physically accurate”**
(§6.3). Não é que as APIs não existam — ambas existem [EV] — é que a *combinação*
não pode mais ser listada como caminho provado; vira B8.

**D3 — KTX2/WebP: a frase curta “não suporta” induz erro; a distinção é formato × sintaxe.**
Lida depressa, a síntese (“sem … extensões de textura glTF”, “rejeitar … basisu/webp”
no passo 6 de §11.2) sugere que KTX2/WebP são formatos mortos no Bevy pinado.
A tabela 0.20.1 diz o contrário com asterisco: o Bevy **suporta os formatos**
KTX2/WebP, mas **não a sintaxe das extensões** glTF (#19104) (§1). A conclusão
operacional da síntese (nada de textura via extensão dentro do GLB) está certa e
mantida (B2); a de B3 (KTX2 avulso) é que muda de tom: de “impossível” para
“possível em nível de *loader*, não provado neste *build*” **[NV]**.

**D4 — Meshopt tem dois tokens na emissão, um só na tabela do Bevy.**
A síntese tratava “meshopt” como uma coisa só. O manual 5.2 LTS do Blender expõe
a escolha `EXT_meshopt_compression` × `KHR_meshopt_compression` na exportação
[EV] (§1.2), enquanto a tabela do `bevy_gltf` só julga a `EXT_` (❌) e omite a `KHR_`.
Instrução operacional corrigida: desligar **os dois**; tratar a `KHR_` como não
suportada por presunção conservadora (status no registro Khronos **[NV]** neste passe).

**Não-divergências registradas (conferidas e mantidas):** sem Draco/meshopt/
quantização/`EXT_mesh_gpu_instancing` no GLB; PNG/JPEG embutidos como piso da spec;
OGG Vorbis por *default* com WAV/MP3/FLAC atrás de *features*; `FontLoader` só
`ttf`/`otf` com variável **[NV]**; `DistanceFog` com quatro *falloffs*; validator
≠ carregabilidade (allowlist separada); tetos da síntese (§§0.3/11.3) intactos.

---

## 10. Fontes primárias consultadas (acesso 13/12/2026)

| Tema | Fonte primária (URL) | Rótulo |
|---|---|---|
| Extensões `bevy_gltf` 0.20.1 (Draco/meshopt/quantização/Basisu/WebP/instancing) | https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ | [EV] |
| `ImageFormat` (PNG/JPEG/KTX2/WebP, sem SVG) `bevy_image` 0.20.1 | https://docs.rs/bevy_image/0.20.1/bevy_image/enum.ImageFormat.html | [EV] |
| `AudioLoader` 0.20.1 + fonte (`vorbis` default; *panic* sem *feature*) | https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html · https://docs.rs/bevy_audio/0.20.1/src/bevy_audio/audio_source.rs.html | [EV] |
| `FontLoader` 0.20.1 (só `ttf`/`otf`) e `Font` (uma *face* por asset) | https://docs.rs/bevy_text/0.20.1/src/bevy_text/font_loader.rs.html · https://docs.rs/bevy_text/0.20.1/bevy_text/struct.Font.html | [EV] |
| `bevy_hanabi` 0.20.0 (`bevy ^0.20`, MSRV 1.97.1, MIT/Apache-2.0) | https://crates.io/crates/bevy_hanabi · https://github.com/djeedai/bevy_hanabi · https://github.com/djeedai/bevy_hanabi/blob/main/CHANGELOG.md · https://docs.rs/crate/bevy_hanabi/0.20.0 (falha de docs) | [EV] |
| `VisibilityRange` 0.20.1 (HLOD manual, não propaga) | https://docs.rs/bevy_camera/0.20.1/bevy_camera/visibility/struct.VisibilityRange.html | [EV] |
| `Atmosphere` 0.20.1 (`bevy_light`), *plugin* e combinação não testada | https://docs.rs/bevy_light/0.20.1/bevy_light/atmosphere/struct.Atmosphere.html · https://docs.rs/bevy_pbr/0.20.1/src/bevy_pbr/atmosphere/mod.rs.html | [EV] |
| `DistanceFog`/`FogFalloff` 0.20.1 | https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.DistanceFog.html | [EV] |
| `VolumetricFog` 0.20.1 (módulo) | https://docs.rs/bevy_pbr/0.20.1/src/bevy_pbr/volumetric_fog/mod.rs.html | [EV] |
| Spec glTF 2.0.1 — imagens PNG/JPEG (§3.8.3) e extensões (§3.12) | https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#images · https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#specifying-extensions | [EV] |
| glTF-Validator (Apache-2.0; relatório JSON; exit ≠0) | https://github.com/KhronosGroup/glTF-Validator | [EV] |
| Manual Blender 5.2 LTS — exportação glTF (Draco, EXT/KHR meshopt) | https://docs.blender.org/manual/en/5.2/addons/scene_gltf2.html | [EV] |
| *Build* local: pin e *defaults* do cliente | `crates/cliente/Cargo.toml:8` (leitura local, 13/12/2026) | [EV local] |

*Fim. Próximo passo sugerido (sem executar aqui): os spikes de B3/B6/B7/B8 na
árvore pinada `=0.20.1` — nenhum asset entra em `assets/` sem passar pelo
validator + allowlist de §7 e pela linha no manifesto (§11 da síntese).*
