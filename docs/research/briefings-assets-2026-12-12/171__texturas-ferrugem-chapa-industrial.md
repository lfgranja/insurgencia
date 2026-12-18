# 171 — Textura de ferrugem em chapa industrial (conjunto PBR)

> Briefing executável. Termos glossados na 1ª ocorrência: **diffuse** (difusa/albedo), **normal map** (mapa de normais), **roughness** (rugosidade), **tile** (repetição), **seam** (emenda), **metallic** (metalicidade: quanto a superfície se comporta como metal).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 171__texturas-ferrugem-chapa-industrial |
| Asset (pt-BR) | Conjunto de chapa de metal enferrujado da Industrial — difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P0 (§8.1 da síntese) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); 170 (mesmo pipeline de descenso/empacotamento) |
| Bloqueia (IDs) | ambiente 080–095 (fábrica/Industrial); props 100–110 (máquinas, aqueduto) |
| Impacto no jogador | identidade da Industrial + legibilidade (chapa enferrujada × “metal cortável/etapa de sabotagem” não podem se confundir — ver §1) |
| Esforço estimado | S — fonte CC0 satisfaz o conjunto; o cuidado extra é o empacotamento de rugosidade/metalicidade (§4) |
| Estado no repo hoje | existe procedural — cliente “sem texturas”, `StandardMaterial` só com `base_color` (`crates/cliente/src/main.rs:6`, materiais em `:283`) |

## 1. Objetivo e papel no jogo

Revestimento de chapas da Industrial / Ocupação da Fábrica (GDD §13.3): paredes de galpão, portas, máquinas paradas. O jogador reconhece a rota pelo metal oxidado — e, pelo contraste, distingue “chapa velha de cenário” de objetos interativos (alavanca, máquina de sabotagem), que **não** herdam esta textura como sinal único.

Sem este conjunto, vale o cinza/laranja procedural atual (`crates/cliente/src/main.rs`); fallback greybox sem identidade industrial.

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE] (GDD §13.3, Industrial):** ferrugem, grafite e amarelo de segurança. O amarelo **não** entra na foto (faixa de segurança é pintura de cenário/material separado); a chapa dessaturada tende a ferrugem/grafite.
- **LOCKS:** oxidação contínua, sem motivo figurativo; repetir sem emenda; nada de texto, placa legível, logo ou marca real na chapa (letreiro, quando houver, é prop separado — síntese §8.2).
- **EXCLUDES:** texto em IA (fonte é fotografia CC0, não geração), marca real, brilho fantástico, “furdunço” horroroso como decoração — a precariedade é condição material, não cenário exótico (GDD §13.5).
- Corporação = frio/ordenado/serial × Comuna = quente/manual (síntese §8): a chapa pode servir aos dois lados pela cor do material vizinho; a textura em si é neutra e dessaturada.

## 3. Entregáveis (lista fechada)

1. `texturas/ferrugem-chapa-industrial/ferrugem-chapa_diff_512.png` — difusa dessaturada, sRGB.
2. `texturas/ferrugem-chapa-industrial/ferrugem-chapa_nor_gl_512.png` — normais OpenGL, linear.
3. `texturas/ferrugem-chapa-industrial/ferrugem-chapa_metallic_roughness_512.png` — empacotado p/ Bevy (G = rugosidade da fonte; B = metalicidade derivada, §4), linear. (A `Rough` solta da fonte fica só como master fora do pacote.)
4. Registro no manifesto (§6) + snapshot da licença (§6).
5. Captura do teste cubo 3×3 no cliente (§8). Nenhum 2K/4K/8K embarca.

## 4. Especificações técnicas

- **Fonte verificada (primária):** slug Poly Haven `rusty_metal_sheet` [EV: `https://api.polyhaven.com/files/rusty_metal_sheet`, consultada em 2026-12-12 — chaves `Diffuse`, `nor_gl`, `Rough` nos tamanhos 1k/2k/4k/8k/16k; 1K JPG: difusa 793.031 bytes, `nor_gl` 409.291 bytes, rugosidade 626.838 bytes]. Página do asset `https://polyhaven.com/a/rusty_metal_sheet` **[NV — confirmar na descarga]**.
- **Licença:** CC0 [EV: `https://polyhaven.com/license`]. Backup ambientCG CC0 [EV: `https://docs.ambientcg.com/license`], verificado via API [EV: `https://ambientcg.com/api/v3/assets?q=rust&type=material&limit=3&include=downloads,maps,title` → `Metal064`, mapas `color/displacement/normal/roughness/metalness`; e `q=metal+plate` → `DiamondPlate009`]. Orientação GL/DX do `normal` ambientCG: **[NV]** até abrir o pacote.
- **Embarque:** PNG 512×512² por mapa (1K descendido; nunca 4K/8K+; teto §8.1 da síntese = 512–1024², 1024 só com evidência no §8). Conversão PNG→GLB/KTX2: **[NV]** (spike 003–007). Sem ICC (síntese §11.2).
- **Tile em metros:** 1 tile = **1,5 m × 1,5 m** (uma chapa grande); juntas de chapa, quando existirem no cenário, são geometria/material separado — não fingir junta dentro da foto repetida.
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]:
  - difusa sRGB em `base_color_texture` (branco = textura como está; `base_color` tinge por multiplicação) [EV].
  - `nor_gl` linear em `normal_map_texture` (`is_srgb=false`; exemplo oficial na doc) [EV]; sem `flip_normal_map_y` p/ `nor_gl` [EV]; tangentes obrigatórias (`Mesh::generate_tangents`) [EV].
  - **`metallic_roughness_texture`:** G = rugosidade, B = metalicidade; valores × escalares; p/ valer só a textura, `metallic` e `perceptual_roughness` = 1,0 [EV]. A doc nota que metal **corroído é híbrido** (valores intermediários de `metallic`) [EV campo `metallic`] — logo: B derivado da intuição da foto (óxido ≈ 0; grafite/metálico exposto sobe), **registrado como decisão de autoria no manifesto**, não como dado da fonte (a fonte não entrega mapa de metalicidade neste slug — chaves da API sem `Metal` [EV acima: só `Diffuse/nor_gl/Rough/...`]).
- **Dessaturação p/ paleta [HIPÓTESE]:** saturação da difusa reduzida rumo a ferrugem/grafite (§2); matiz fino via `base_color` multiplicativo.

## 5. Caminho de produção

1. Descarregar só o 1K de `https://api.polyhaven.com/files/rusty_metal_sheet` [EV §4]; originais fora do pacote (`tools/originals/`), com hash (§6).
2. Dessaturar a difusa (§2/§4); `nor_gl` intacto.
3. Descender a 512² mantendo alinhamento dos 3 mapas.
4. Empacotar `metallic_roughness` (G da fonte; B = metalicidade autoral híbrida, §4) e anotar a decisão/evidência no manifesto.
5. Teste cubo 3×3 (§8) → manifesto + licença. Greybox provisório: material procedural atual.

## 6. Licença e proveniência (ação obrigatória)

- CC0-1.0 [EV: `https://polyhaven.com/license`]; crédito facultativo [EV], registro no manifesto obrigatório por rastreabilidade.
- Snapshot datado (2026-12-12) da página de licença em `assets/LICENSES/`, **antes** de copiar p/ `git` (síntese §11.2).
- Manifesto (§11.1 da síntese) por arquivo-fonte e derivado: `id, caminho, tipo, estado, licenca_spdx=CC0-1.0, fonte_url (API/dl), autor, data_aquisicao, sha256 (fonte + derivado + edição), bytes, restricoes, tecnico{textura_max:512, alpha:não}, verificacao{raster-QA, em-engine, aprovado_por}` — mais a nota de autoria do canal B (§4), que é **edição nossa**, não dado CC0.
- Não embarcar previews/logotipos Poly Haven (fora do CC0; ToS §4) [EV: `https://polyhaven.com/license`].
- **Pendência [NV]:** inspeção visual dos pixels descarregados (verificação atual = metadados da API + licença).

## 7. Acessibilidade e localização

- Identidade da rota também por silhueta/forma do galpão (GDD §13.2–13.3); a ferrugem nunca é o único sinal de “interativo” — alavanca/máquina têm forma e prompt próprios.
- Daltonismo: identidade não depende de distinguir ferrugem de grafite só por matiz; contraste figura/fundo ≥3:1 p/ elementos gráficos (síntese §7.3) conferido no screenshot do §8.
- Escala 200% de UI não se aplica; HUD intacto.
- pt-BR nos nomes finais; termos estrangeiros glossados na 1ª ocorrência (§2/§4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 PNGs do §3 em 512×512² (1024 só justificado), sem ICC; bytes no manifesto.
- [ ] Raster-QA (`--expect-size 512x512`, sem alpha); contact-sheet conferida.
- [ ] Emenda: 3×3 sem descontinuidade visível em escala nativa/distância mínima (limiar do spike **[NV]**).
- [ ] **Teste cubo 3×3 no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`), screenshot nativo: oxidação lê como superfície (não como líquido), brilho especular coerente com o canal B híbrido, sem inversão de normais.
- [ ] `metallic_roughness` com escalares = 1,0 conferido no material de teste [EV §4]; difusa sRGB, demais lineares.
- [ ] Manifesto + licença arquivados antes do commit; Σ bytes dentro do teto de Texturas (síntese §11.3).

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** o canal B autoral errado deixa a chapa “cromada” ou “borracha”. **Mitigação:** aprovar no cubo 3×3 com luz/escala de jogo; ajustar B (edição registrada) em vez de trocar de fonte.
- **Alternativa verificada:** ambientCG `Metal064` (com `metalness` próprio) [EV §4] — a orientação do normal é **[NV]**; só migrar se a foto Poly Haven falhar visualmente.
- **Pendências [NV]:** sampler/repeat e KTX2 (spike 003–007); inspeção visual do download.
- Fallback: material procedural atual; nunca textura sem licença arquivada.
