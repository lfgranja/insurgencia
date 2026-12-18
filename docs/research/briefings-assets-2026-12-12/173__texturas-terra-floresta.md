# 173 — Textura de terra da Floresta (chão)

> Briefing executável. Termos glossados na 1ª ocorrência: **diffuse** (difusa/albedo), **normal map** (mapa de normais), **roughness** (rugosidade), **tile** (repetição), **seam** (emenda).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 173__texturas-terra-floresta |
| Asset (pt-BR) | Conjunto de chão de floresta (terra/serapilheira) — difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P0 (§8.1 da síntese: “terra Forest”) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); 170 (mesmo pipeline) |
| Bloqueia (IDs) | ambiente 080–095 (Ilhas da Autossuficiência/Floresta) |
| Impacto no jogador | identidade da rota Superior + legibilidade de chão transitável × talude |
| Esforço estimado | S — fonte CC0 pronta; atenção só à dessaturação (foto de floresta tende a saturar verde) |
| Estado no repo hoje | existe procedural — cliente sem texturas, `CORES_TERRENO` chapado (`crates/cliente/src/main.rs:6`, `:71`) |

## 1. Objetivo e papel no jogo

Chão das Ilhas da Autossuficiência (Rota Superior/Floresta, GDD §13.3): onde se coleta (`coletar_materiais`), caminha-se e se sinaliza. É a primeira superfície “natural” do jogador — precisa ler como terra pisável, sem virar tapete verde de jogo genérico.

Ausente: vale o verde chapado `CORES_TERRENO`; a rota perde identidade material (fallback greybox).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE] (GDD §13.3, Floresta):** verde-água, terracota e cinza-pedra. A foto é dessaturada rumo a esse conjunto; terracota entra por tintura de material — **não** pintar manchas terracota na foto (viraria padrão repetível falso).
- **LOCKS:** terra/serapilheira contínua e pisável; sem caminho desenhado, sem clareira com “seta” implícita (sinal de navegação é geometria/HUD, não textura); repetir sem emenda.
- **EXCLUDES:** texto/marca real (foto CC0, sem geração), criatura/objeto figurativo embutido na foto, fantasia (cogumelos brilhantes, musgo neon), estetização de pobreza (GDD §13.5) — aqui nem se aplica: é chão de trabalho/coleta.

## 3. Entregáveis (lista fechada)

1. `texturas/terra-floresta/terra-floresta_diff_512.png` — difusa dessaturada, sRGB.
2. `texturas/terra-floresta/terra-floresta_nor_gl_512.png` — normais OpenGL, linear.
3. `texturas/terra-floresta/terra-floresta_rough_512.png` — rugosidade-fonte (master); derivado `terra-floresta_metallic_roughness_512.png` (G = rugosidade, B = 0) se o spike exigir (§4).
4. Manifesto (§6) + snapshot da licença (§6).
5. Captura do teste cubo 3×3 no cliente (§8). Nada de 2K+ embarcado.

## 4. Especificações técnicas

- **Fonte verificada (primária):** slug Poly Haven `forest_floor` [EV: `https://api.polyhaven.com/files/forest_floor`, 2026-12-12 — `Diffuse`/`nor_gl`/`Rough` em 1k–8k; 1K JPG: difusa 1.329.853 bytes, `nor_gl` 1.380.104 bytes, rugosidade 736.353 bytes]. Página `https://polyhaven.com/a/forest_floor` **[NV — confirmar na descarga]**.
- **Licença:** CC0 [EV: `https://polyhaven.com/license`]. Backup ambientCG CC0 [EV: `https://docs.ambientcg.com/license`], verificado [EV: `https://ambientcg.com/api/v3/assets?q=forest+ground&type=material&limit=3&include=downloads,maps,title` → `Ground106`, mapas `color/displacement/normal/roughness/ambient-occlusion`]. Normal GL/DX ambientCG **[NV]**.
- **Embarque:** PNG 512×512² (1K descendido; teto §8.1 512–1024²; nunca 4K/8K); sem ICC (síntese §11.2); PNG→GLB/KTX2 **[NV]** (spike 003–007).
- **Tile em metros:** 1 tile = **2,0 m × 2,0 m** de chão.
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: difusa sRGB → `base_color_texture` (`base_color × textura`) [EV]; `nor_gl` linear (`is_srgb=false`, exemplo oficial) [EV], sem flip p/ `nor_gl` [EV], tangentes obrigatórias [EV]; rugosidade via `metallic_roughness_texture` (G/B, escalares 1,0) [EV] — B = 0 (terra é dielétrica).
- **Dessaturação p/ paleta [HIPÓTESE]:** reduzir saturação (verde de foto de floresta costuma vir “ligado” demais p/ o low-poly facetado da síntese §8); matiz fino pelo `base_color` multiplicativo.

## 5. Caminho de produção

1. Descarregar o 1K de `https://api.polyhaven.com/files/forest_floor` [EV §4]; originais fora do pacote, hash no manifesto (§6).
2. Dessaturar a difusa (§2/§4) — registrar fator/ferramenta; `nor_gl`/`rough` só descem.
3. Descender a 512² alinhado; empacotar rugosidade (B=0) se aplicável.
4. Teste cubo 3×3 (§8) → manifesto/licença. Greybox: `CORES_TERRENO`.

## 6. Licença e proveniência (ação obrigatória)

- CC0-1.0 [EV: `https://polyhaven.com/license`]; crédito facultativo, registro obrigatório.
- Snapshot datado (2026-12-12) em `assets/LICENSES/` antes de copiar p/ `git` (síntese §11.2).
- Manifesto (§11.1) fonte + derivados: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{textura_max:512, alpha:não, tile_m:2.0}, verificacao{raster-QA, em-engine, aprovado_por}`.
- Não embarcar previews/logotipos do site (fora do CC0) [EV: `https://polyhaven.com/license`].
- **Pendência [NV]:** inspeção visual dos pixels descarregados (verificação = API + licença).

## 7. Acessibilidade e localização

- Chão nunca é o único sinal de rota (silhueta da ilha + cor, GDD §13.2); jogador/props/coleta sobre a terra mantêm contraste ≥3:1 (síntese §7.3), conferido no screenshot.
- Daltonismo: “verde × terracota” não pode ser a única distinção entre superfícies — relevo do `nor_gl` e da geometria carregam o sinal.
- Escala 200% de UI não se aplica; HUD intacto.
- pt-BR nos nomes; termos estrangeiros glossados na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] PNGs do §3 em 512×512² (1024 só justificado), sem ICC; bytes no manifesto.
- [ ] Raster-QA `--expect-size 512x512` + contact-sheet (3×3).
- [ ] Emenda 3×3 sem descontinuidade visível em escala nativa/mínima (limiar do spike **[NV]**).
- [ ] **Teste cubo 3×3 no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`): terra lê como chão pisável (não como tapete), sem moiré a distância, normais corretas.
- [ ] Espaços de cor (§4); saturação final dentro do alvo §2 (julgar lado a lado com 170/174 no mesmo screenshot).
- [ ] Manifesto + licença antes do commit; bytes no teto de Texturas (síntese §11.3).

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** foto de floresta com folhas grandes vira “papel de parede” repetitivo no 3×3. **Mitigação:** backup ambientCG `Ground106` [EV §4]; ou aceitar só após variar rotação de UV no ambiente (080–095).
- **Pendências [NV]:** sampler/repeat + KTX2 (spike); inspeção visual.
- Fallback: `CORES_TERRENO` procedural; nunca textura sem licença arquivada.
