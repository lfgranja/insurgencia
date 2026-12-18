# 170 — Textura de concreto da Cidade (conjunto PBR)

> Briefing executável. Preencher/produzir conforme §§1–9. Termos em inglês glossados na 1ª ocorrência: **diffuse** (difusa/albedo: cor base sem luz), **normal map** (mapa de normais: relevo simulado), **roughness** (rugosidade: quão fosco/brilhante), **tile** (repetição/ladrilho: unidade que se repete), **seam** (emenda: junção entre repetições).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 170__texturas-concreto-cidade |
| Asset (pt-BR) | Conjunto de textura de concreto da Cidade — difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P0 (§8.1 da síntese) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); direção de arte travada (001–002) |
| Bloqueia (IDs) | ambiente 080–095 (chão/paredes da Cidade); props 040–051 que assentam no chão urbano |
| Impacto no jogador | legibilidade de gameplay (chão × talude × rota) + identidade (Cidade) |
| Esforço estimado | S — fonte CC0 já satisfaz o conjunto; restam descarga 1K, dessaturação, descenso e teste 3×3 |
| Estado no repo hoje | existe procedural — cliente “sem texturas”, `StandardMaterial` só com `base_color` (`crates/cliente/src/main.rs:6`, `CORES_TERRENO` em `:71`, materiais em `:283`) |

## 1. Objetivo e papel no jogo

Chão e superfícies construídas das Ilhas da Ação Direta (Cidade, GDD §13.3). O jogador lê “esta ilha é a Cidade” também pelo piso: calçamento/concreto gasto, distinto da terra da Floresta (173), da lama do Delta (174) e da pedra do talude (175).

Sem este conjunto, a Cidade fica no cinza procedural atual (`CORES_TERRENO`), indistinguível por material das demais rotas — fallback greybox aceitável no MVP, mas sem identidade de rota.

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE] (GDD §13.3, Cidade):** cinza-concreto, ocre e faixa vermelha de sinalização. A textura entra já dessaturada para essa paleta (síntese §8, “textura só de apoio (dessaturada p/ paleta §13.3 [HIPÓTESE])”); o vermelho de sinalização **não** é pintado na textura — continua por material/placa separada, para não virar sinal de gameplay falso.
- **LOCKS:** repetir sem emenda visível; grão fino (sem rachadura grande que vire leitura de “dano jogável”); sem texto, marca real, grafite figurativo ou logo de qualquer tipo; semStage de luz embutida (nada de sombra/contraste de foto no albedo).
- **EXCLUDES:** texto em IA (não se aplica — fonte é fotografia de superfície CC0), marca real em placas/remendos, efeito fantástico (brilho mágico, musgo fluorescente).
- Corporação × Comuna (síntese §8): aqui é superfície neutra da ilha; o contraste frio/ordenado × quente/manual fica para props e cartazes, não para sujar o piso.

## 3. Entregáveis (lista fechada)

1. `texturas/concreto-cidade/concreto-cidade_diff_512.png` — difusa dessaturada, sRGB [EV §4].
2. `texturas/concreto-cidade/concreto-cidade_nor_gl_512.png` — normais OpenGL (`nor_gl`), linear.
3. `texturas/concreto-cidade/concreto-cidade_rough_512.png` — rugosidade-fonte (p/ empacotar, §4), linear.
4. `texturas/concreto-cidade/concreto-cidade_metallic_roughness_512.png` — derivado empacotado p/ Bevy (G = rugosidade, B = 0), linear. (Opcional de embarque: gerar só se o spike confirmar o uso, §9.)
5. Registro no manifesto (§6) + snapshot da licença em `LICENSES/` (§6).
6. Captura de referência do teste no cliente (§8). Nenhum arquivo 2K/4K/8K embarca; o 1K-fonte fica fora do pacote (§5).

## 4. Especificações técnicas

- **Fonte verificada (primária):** slug Poly Haven `concrete_floor` [EV: API ao vivo `https://api.polyhaven.com/files/concrete_floor`, consultada em 2026-12-12 — chaves `Diffuse`, `nor_gl`, `Rough` presentes nos tamanhos 1k/2k/4k/8k; URLs 1K do tipo `https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/concrete_floor/concrete_floor_diff_1k.jpg`]. Tamanhos 1K JPG lidos na API [EV]: difusa 927.975 bytes; `nor_gl` 883.889 bytes; rugosidade 503.981 bytes. Página do asset: `https://polyhaven.com/a/concrete_floor` **[NV — a confirmar na descarga; o slug foi verificado pela API, não pela página]**.
- **Licença da fonte:** Poly Haven declara todos os assets (texturas incluídas) sob CC0 [EV: `https://polyhaven.com/license` — “All assets … are licensed as CC0”, uso comercial e redistribuição permitidos, crédito não exigido]. Alternativa ambientCG também CC0 [EV: `https://docs.ambientcg.com/license`]; backup verificado via API [EV: `https://ambientcg.com/api/v3/assets?q=concrete&type=material&limit=3&include=downloads,maps,title` → `Concrete049`, mapas `color/displacement/normal/roughness/ambient-occlusion`] — só usar se o primário falhar no teste visual (§9); a orientação GL/DX do `normal` ambientCG é **[NV]** até abrir o pacote.
- **Embarque:** PNG 512×512² por mapa (descenso do 1K; teto-síntese §8.1 = 512–1024², **nunca** 4K/8K). Subir a 1024² só com evidência do teste 3×3 (§8) de perda de leitura. PNG→GLB/KTX2 externo é caminho do template §4; a conversão definitiva é **[NV]** até o spike do bloco 003–007 (manifestar caminho escolhido e tamanho final — §6).
- **Tile (repetição) em metros:** 1 tile = **2,0 m × 2,0 m** de mundo (chão/parede da Cidade). A repetição é por escala de UV/repeat do material, não por nova imagem.
- **Bevy 0.20.1 / `bevy_pbr::StandardMaterial`** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]:
  - difusa → `base_color_texture`; cor final = `base_color × textura` — deixar `base_color` branco p/ mostrar a textura como está, ou tingir pela paleta [EV campo `base_color_texture`].
  - normais `nor_gl` → `normal_map_texture`, **linear** (`is_srgb = false` no loader; o exemplo da doc oficial usa exatamente esse ajuste) [EV campo `normal_map_texture`]. Usar `nor_gl` dispensa `flip_normal_map_y` (esse campo é p/ normais DirectX) [EV campo `flip_normal_map_y`]. Normais exigem UVs + tangentes (`Mesh::generate_tangents`) [EV notas do campo].
  - rugosidade: o slot único é `metallic_roughness_texture` (G = rugosidade, B = metalicidade, multiplicados pelos escalares `perceptual_roughness`/`metallic`; p/ usar só a textura, escalares = 1,0) [EV campo `metallic_roughness_texture`]. Logo, empacotar a `Rough` da fonte no canal G (B = 0 ⇒ `metallic` efetivo 0) **ou** fixar o escalar e não embarcar textura de rugosidade — decisão do spike, registrar no manifesto.
  - API exata de sampler/repeat na 0.20.1: **[NV]** (síntese §8.1) — não assumir nome de campo sem o spike.
- **Dessaturação p/ paleta [HIPÓTESE]:** reduzir a saturação da difusa na pós (alvo qualitativo: cinza-concreto levemente ocre, sem cor saturada de foto); o acerto fino de matiz vai no `base_color` do material (multiplicativo, reversível), não em repintar o master a cada ajuste.
- Espaços de cor: difusa **sRGB**; `nor_gl` e rugosidade **lineares** (nunca sRGB — erro clássico de iluminação, [EV exemplo da doc]).
- Sem perfil ICC embutido no embarque (síntese §11.2: “textura ≤2048² s/ ICC”).

## 5. Caminho de produção

1. Descarregar **só o 1K** (`*_diff_1k.jpg`, `*_nor_gl_1k.jpg`, `*_rough_1k.jpg`) de `https://api.polyhaven.com/files/concrete_floor` [EV §4]; guardar os originais **fora** do pacote (ex.: `tools/originals/`), com hash (§6). Não embarcar 4K/8K.
2. Dessaturar a difusa p/ a paleta [HIPÓTESE] da Cidade (§2) em editor raster (Krita/GIMP — ferramenta e versão no manifesto); manter `nor_gl`/`rough` intactos (só descenso).
3. Descender 1024→512 mantendo tile (§4); conferir que os 3 mapas continuam pixel-alinhados (mesmo crop/escala).
4. Empacotar rugosidade (G) se o spike exigir `metallic_roughness_texture` (§4).
5. Teste cubo 3×3 no cliente (§8) → manifesto + snapshot de licença. Greybox provisório até lá: `CORES_TERRENO` atual.

## 6. Licença e proveniência (ação obrigatória)

- **Licença:** CC0-1.0 [EV: `https://polyhaven.com/license`]. Crédito não exigido [EV], mas o manifesto registra mesmo assim (autor/fonte) por rastreabilidade.
- **Snapshot datado:** arquivar o texto da página de licença consultada em 2026-12-12 em `assets/LICENSES/` (nome do arquivo com data), antes de qualquer cópia p/ `git` (QA fail-closed, síntese §11.2).
- **Campos do manifesto** (síntese §11.1, por arquivo embarcado e pelo arquivo-fonte): `id, caminho, tipo, estado, licenca_spdx (CC0-1.0), fonte_url (API + dl), autor, data_aquisicao (2026-12-12), sha256 (fonte e derivado — conversão gera novo hash + campo de edição), bytes, restricoes (nenhuma sob CC0), tecnico{triangulos: n/a, textura_max: 512, alpha: não}, verificacao{raster-QA, em-engine, aprovado_por}`.
- **Restrições:** as texturas CC0 são livres; **não** embarcar previews/renders/logotipos do site Poly Haven (ToS §4 da página de licença, fora do CC0) [EV: `https://polyhaven.com/license`].
- **Pendência [NV]:** inspeção visual dos pixels descarregados (a verificação aqui foi de metadados da API + licença, não da imagem) — fecha no passo 2/§8.

## 7. Acessibilidade e localização

- A textura não carrega sozinha nenhuma informação de gameplay (rota se lê por silhueta + cor da ilha, GDD §13.2/§13.3); personagens/props sobre o piso mantêm contraste de gráfico ≥3:1 (WCAG pela síntese §7.3) — conferir no screenshot do §8, não na textura crua.
- Daltonismo: nenhuma troca de textura é necessária (a forma do mundo não muda); piso dessaturado não pode virar o único sinal de “Cidade”.
- Escala 200% (UI) não se aplica a textura de mundo; HUD/contadores intactos.
- pt-BR: material final usa nomes pt-BR (`concreto-cidade_*`); termos estrangeiros (`diffuse/normal/roughness/tile`) glossados na 1ª ocorrência no material final (cabeçalho deste briefing).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Arquivos do §3 existem em 512×512² (ou 1024² justificado), PNG, sem ICC; tamanhos registrados no manifesto.
- [ ] Raster-QA (`asset_report.py` da skill create-game-assets): `--expect-size 512x512`, alpha **não** requerido (superfície opaca; falhar se houver alpha espúrio); contact-sheet conferida.
- [ ] **Emenda:** repetição 3×3 (9 tiles) sem linha de descontinuidade visível em escala nativa e na distância mínima de câmera; diferença de borda oposta dentro do limiar aprovado no spike **[limiar NV até o spike]**.
- [ ] **Teste cubo 3×3 no cliente:** cena temporária no cliente Bevy (cubo 1 m, material com o conjunto, repetição 3×3 na face) rodada com `cargo run -p insurgencia-cliente -- --minimizado` (janela minimizada é obrigatória p/ agentes); screenshot em resolução nativa arquivado; normais conferidas com tangentes geradas (relevo lê como congênito, não invertido).
- [ ] Cores: difusa em sRGB; `nor_gl`/`rough` lineares (loader com `is_srgb=false` onde aplicável, [EV §4]).
- [ ] Licença arquivada + manifesto preenchido com hashes (§6) **antes** do commit.
- [ ] Orçamento: Σ bytes do conjunto dentro da categoria Texturas (síntese §11.3) — registrar o valor, sem estourar o teto do pacote.

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** a foto 1K pode repetir demais em área grande (padrão visível no 3×3). **Mitigação:** variar rotação de UV entre tiles no ambiente (bloco 080–095) ou trocar p/ o backup ambientCG `Concrete049` [EV §4].
- **Pendência [NV]:** API exata de sampler/repeat e o caminho PNG→KTX2 na 0.20.1 (spike 003–007). Se o spike exigir textura empacotada, o entregável 4 do §3 deixa de ser opcional.
- **Pendência [NV]:** inspeção visual do download (§6).
- Fallback: manter o cinza procedural (`CORES_TERRENO`) — nunca embarcar textura sem licença arquivada.
