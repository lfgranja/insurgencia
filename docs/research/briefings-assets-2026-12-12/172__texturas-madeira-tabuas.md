# 172 — Textura de tábuas de madeira (ponte/barricada)

> Briefing executável. Termos glossados na 1ª ocorrência: **diffuse** (difusa/albedo), **normal map** (mapa de normais), **roughness** (rugosidade), **tile** (repetição), **seam** (emenda entre repetições).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 172__texturas-madeira-tabuas |
| Asset (pt-BR) | Conjunto de tábuas weathered p/ ponte e barricada — difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P0 (§8.1 da síntese: “tábuas ponte/barricada”) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); 170 |
| Bloqueia (IDs) | props P0 040–051 (barricada construível `construir_barreira`); ambiente 080–095 (ponte `construir_ponte`, travessia do Delta) |
| Impacto no jogador | legibilidade de gameplay — tábua de ponte/barricada é construção do jogador, não cenário |
| Esforço estimado | S — fonte CC0 pronta; o ponto de atenção é orientação/repetição ao longo da tábua (§4) |
| Estado no repo hoje | existe procedural — sim já tem `construir_barreira`/`construir_ponte` sem textura de tábua embarcada; cliente sem texturas (`crates/cliente/src/main.rs:6`) |

## 1. Objetivo e papel no jogo

Revestimento das construções de madeira que os jogadores erguem e atravessam: barricada (`construir_barreira`) e ponte (`construir_ponte`) do sim, além de anteparos dacha do ambiente. O jogador deve ler, a distância de jogo: “isto é madeira construída (dá p/ interagir/atravessar/destruir), não pedra nem chapa”.

Ausente: tudo em cor chapada procedural — perde-se a distinção material ponte/barricada × talude/chapa (fallback greybox).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE]:** transversal às rotas (GDD §13.3 não dá cor própria à madeira construída); dessaturar rumo a marrom-quente contido, sem inventar cor de rota. Sobreposição manual/coletiva (Comuna, síntese §8) lê-se na **geometria** das tábuas (variação tábua a tábua), não pintando bandeira/logotipo na foto.
- **LOCKS:** tábuas horizontais legíveis como peças; veios sem motivo figurativo; repetir sem emenda; sem texto, marca real, entalhe/símbolo religioso/político desenhado na textura.
- **EXCLUDES:** texto em IA (fonte CC0 fotográfica), marca real, efeito fantástico (brilho/esporos), horror de pobreza como decoração (GDD §13.5) — madeira gasta é condição material de trabalho, não cenário exótico.

## 3. Entregáveis (lista fechada)

1. `texturas/madeira-tabuas/madeira-tabuas_diff_512.png` — difusa dessaturada, sRGB.
2. `texturas/madeira-tabuas/madeira-tabuas_nor_gl_512.png` — normais OpenGL, linear.
3. `texturas/madeira-tabuas/madeira-tabuas_rough_512.png` — rugosidade-fonte (master) + derivado empacotado `madeira-tabuas_metallic_roughness_512.png` (G = rugosidade, B = 0), linear, se o spike exigir (§4).
4. Registro no manifesto (§6) + snapshot da licença (§6).
5. Captura do teste cubo 3×3 e de um trecho de ponte/barricada-teste (§8). Nada de 2K+ embarcado.

## 4. Especificações técnicas

- **Fonte verificada (primária):** slug Poly Haven `weathered_planks` [EV: `https://api.polyhaven.com/files/weathered_planks`, 2026-12-12 — `Diffuse`/`nor_gl`/`Rough` em 1k–8k; 1K JPG: difusa 599.581 bytes, `nor_gl` 681.552 bytes, rugosidade 218.802 bytes]. Página `https://polyhaven.com/a/weathered_planks` **[NV — confirmar na descarga]**.
- **Licença:** CC0 [EV: `https://polyhaven.com/license`]. Backup ambientCG CC0 [EV: `https://docs.ambientcg.com/license`], verificado [EV: `https://ambientcg.com/api/v3/assets?q=wood+planks&type=material&limit=3&include=downloads,maps,title` → `Planks037A`, mapas `color/displacement/normal/roughness/ambient-occlusion/metalness`]. Orientação GL/DX do normal ambientCG: **[NV]**.
- **Embarque:** PNG 512×512² (1K descendido; teto §8.1 = 512–1024²; nunca 4K/8K); sem ICC (síntese §11.2); PNG→GLB/KTX2 **[NV]** (spike 003–007).
- **Tile em metros:** 1 tile = **2,0 m × 2,0 m** com as tábuas orientadas ao longo do eixo de leitura da peça. Em ponte longa, repetir **ao longo** do comprimento (eixo das tábuas) é permitido; repetir através das tábuas exige a emenda do §8 aprovada — a largura de peça de cada tábua na foto é **[NV]** até a inspeção visual e deve constar de uma linha no manifesto após o §8.
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: difusa sRGB → `base_color_texture` (cor final = `base_color × textura`) [EV]; `nor_gl` linear → `normal_map_texture` com `is_srgb=false` (exemplo oficial) [EV], sem `flip_normal_map_y` p/ `nor_gl` [EV], tangentes via `Mesh::generate_tangents` [EV]; rugosidade só via `metallic_roughness_texture` (G = rugosidade, B = metalicidade; escalares 1,0 p/ valer a textura) [EV]. Madeira construída: descendente de B = 0 (dielétrico).
- **Dessaturação p/ paleta:** saturação reduzida e leve aquecimento contido (§2); acerto fino no `base_color` multiplicativo, não no master.

## 5. Caminho de produção

1. Descarregar o 1K (`weathered_planks_diff/nor_gl/rough_1k.jpg`) de `https://api.polyhaven.com/files/weathered_planks` [EV §4]; originais fora do pacote, com hash (§6).
2. Inspeção visual (orientação das tábuas, largura de peça) — registrar em 1 linha (§4); girar a **imagem inteira** se preciso, nunca tábua a tábua (quebraria a emenda).
3. Dessaturar + descender a 512² (3 mapas alinhados); empacotar rugosidade (G, B=0).
4. Teste cubo 3×3 + peça ponte/barricada no cliente (§8) → manifesto/licença. Greybox: cor chapada atual.

## 6. Licença e proveniência (ação obrigatória)

- CC0-1.0 [EV: `https://polyhaven.com/license`]; crédito facultativo, registro obrigatório.
- Snapshot datado da licença (2026-12-12) em `assets/LICENSES/` antes de copiar p/ `git` (síntese §11.2).
- Manifesto (§11.1) fonte + derivados: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{textura_max:512, alpha:não, tile_m: 2.0}, verificacao{raster-QA, em-engine, aprovado_por}` + linha de orientação/largura de tábua pós-inspeção.
- Não embarcar previews/logotipos do site (fora do CC0) [EV: `https://polyhaven.com/license`].
- **Pendência [NV]:** inspeção visual dos pixels (verificação atual = API + licença).

## 7. Acessibilidade e localização

- Construção do jogador legível por forma + prompt do sim; a madeira nunca é o único sinal de “interativo” (barricada/ponte têm estado no sim e no HUD).
- Daltonismo: distinguir madeira de pedra/chapa não pode depender só de matiz — relevo (`nor_gl`) e silhueta das tábuas mantêm o sinal.
- Contraste de elementos sobre a textura (jogador/props) ≥3:1 conferido no §8 (síntese §7.3).
- pt-BR nos nomes; termos estrangeiros glossados na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] PNGs do §3 em 512×512², sem ICC; bytes no manifesto.
- [ ] Raster-QA `--expect-size 512x512` + contact-sheet.
- [ ] Emenda 3×3 (9 tiles) sem descontinuidade visível em escala nativa e mínima de câmera; repetir só ao longo das tábuas retestado (§4) (limiar do spike **[NV]**).
- [ ] **Teste cubo 3×3 no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`) + trecho de ponte/barricada-teste: veios sem moiré, normais não invertidas, tábuas horizontais quanto ao chão.
- [ ] Espaços de cor corretos (§4); B=0 no empacotado se existir.
- [ ] Manifesto + licença antes do commit; Σ bytes no teto de Texturas (síntese §11.3).

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** repetição através das tábuas denuncia o tile em ponte longa. **Mitigação:** repetir só ao longo (§4) + variação de UV/rotação no ambiente; se falhar, backup ambientCG `Planks037A` [EV §4] (normal GL/DX **[NV]**).
- **Pendências [NV]:** sampler/repeat + KTX2 (spike 003–007); inspeção visual/orientação da foto.
- Fallback: cor chapada procedural; nada embarca sem licença arquivada.
