# 174 — Textura de lama do Delta (chão úmido)

> Briefing executável. Termos glossados na 1ª ocorrência: **diffuse** (difusa/albedo), **normal map** (mapa de normais), **roughness** (rugosidade: zonas úmidas brilham mais), **tile** (repetição), **seam** (emenda).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 174__texturas-lama-delta |
| Asset (pt-BR) | Conjunto de lama marrom do Delta — difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P0 (§8.1 da síntese: “lama Delta”) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); 170; água rasa do 175 (poças sobre a lama) |
| Bloqueia (IDs) | ambiente 080–095 (Delta do Comércio); 172 (pontes sobre a lama — contraste tábua × lama) |
| Impacto no jogador | identidade da rota Inferior + legibilidade “pisável na lama × água rasa × ponte” |
| Esforço estimado | S — fonte CC0 pronta; o cuidado é o brilho de úmido do `rough` (§4) |
| Estado no repo hoje | existe procedural — cliente sem texturas (`crates/cliente/src/main.rs:6`), `CORES_TERRENO` em `:71` |

## 1. Objetivo e papel no jogo

Chão do Delta do Comércio (Rota Inferior, GDD §13.3): margem úmida onde o jogador anda, monta ponte (172) e encontra água rasa (175). A lama é o “terreno trabalhado” do Delta — não pântano decorativo.

Ausente: o Delta fica no verde chapado procedural, sem leitura de margem (fallback greybox).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE] (GDD §13.3, Delta):** verde-pântano, barro e azul de água rasa. A lama dessaturada tende a barro/verde-pântano; o azul pertence à **água** (175), não à lama — se a foto vier azulada, dessaturar mais.
- **LOCKS:** lama contínua com zonas mais lisas (úmidas) lidas pelo `rough`, sem espelho d’água embutido na difusa; repetir sem emenda; sem pegada/marca desenhada como “pista” falsa (pegada de verdade, se um dia houver, é decal do 176, registrada).
- **EXCLUDES:** texto/marca real (foto CC0), lixo figurativo identificável embutido virando “propaganda acidental”, fantasia (lama brilhante/esverdeada neon), miséria estetizada (GDD §13.5) — lama é meio de trabalho/travessia, não cenário exótico.

## 3. Entregáveis (lista fechada)

1. `texturas/lama-delta/lama-delta_diff_512.png` — difusa dessaturada, sRGB.
2. `texturas/lama-delta/lama-delta_nor_gl_512.png` — normais OpenGL, linear.
3. `texturas/lama-delta/lama-delta_rough_512.png` — rugosidade-fonte (master); derivado `lama-delta_metallic_roughness_512.png` (G = rugosidade, B = 0) se o spike exigir (§4).
4. Manifesto (§6) + snapshot da licença (§6).
5. Captura do teste cubo 3×3 no cliente (§8). Nada de 2K+ embarcado.

## 4. Especificações técnicas

- **Fonte verificada (primária):** slug Poly Haven `brown_mud_02` [EV: `https://api.polyhaven.com/files/brown_mud_02`, 2026-12-12 — `Diffuse`/`nor_gl`/`Rough` em 1k–8k; 1K JPG: difusa 527.741 bytes, `nor_gl` 1.397.011 bytes, rugosidade 422.119 bytes]. Página `https://polyhaven.com/a/brown_mud_02` **[NV — confirmar na descarga]**.
- **Licença:** CC0 [EV: `https://polyhaven.com/license`]. Backup ambientCG CC0 [EV: `https://docs.ambientcg.com/license`], verificado via API [EV: `https://ambientcg.com/api/v3/assets?q=mud&type=material&limit=3&include=downloads,maps,title` → `Ground109`, mapas `color/displacement/normal/roughness/ambient-occlusion` — achado pela busca “mud”; **a adequação visual ao Delta é [NV]** até inspeção]. Normal GL/DX ambientCG **[NV]**.
- **Embarque:** PNG 512×512² (1K descendido; teto §8.1 = 512–1024²; nunca 4K/8K); sem ICC (síntese §11.2); PNG→GLB/KTX2 **[NV]** (spike 003–007).
- **Tile em metros:** 1 tile = **2,0 m × 2,0 m** de margem.
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: difusa sRGB → `base_color_texture` [EV]; `nor_gl` linear (`is_srgb=false`; exemplo oficial) [EV], sem flip p/ `nor_gl` [EV], tangentes obrigatórias [EV]; rugosidade via `metallic_roughness_texture` (G = rugosidade, B = metalicidade; escalares 1,0 p/ uso exclusivo da textura) [EV] — B = 0; **o brilho de úmido vem só do G baixo nas zonas lisas da foto**, sem `metallic`.
- **Dessaturação p/ paleta [HIPÓTESE]:** saturação reduzida rumo a barro/verde-pântano (§2); qualquer azul residual na difusa sai na dessaturação (azul = água do 175).

## 5. Caminho de produção

1. Descarregar o 1K de `https://api.polyhaven.com/files/brown_mud_02` [EV §4]; originais fora do pacote, hash no manifesto (§6).
2. Dessaturar (§2/§4); conferir que o `rough` mantém contraste úmido/seco (não “lavar” junto com a difusa).
3. Descender a 512² alinhado; empacotar rugosidade (B=0) se aplicável.
4. Teste cubo 3×3 (§8) **com o plano de água do 175 na mesma cena** (margem lama×água) → manifesto/licença. Greybox: `CORES_TERRENO`.

## 6. Licença e proveniência (ação obrigatória)

- CC0-1.0 [EV: `https://polyhaven.com/license`]; crédito facultativo, registro obrigatório.
- Snapshot datado (2026-12-12) em `assets/LICENSES/` antes de copiar p/ `git` (síntese §11.2).
- Manifesto (§11.1) fonte + derivados: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{textura_max:512, alpha:não, tile_m:2.0}, verificacao{raster-QA, em-engine, aprovado_por}`.
- Não embarcar previews/logotipos do site (fora do CC0) [EV: `https://polyhaven.com/license`].
- **Pendência [NV]:** inspeção visual dos pixels (verificação = API + licença); adequação do backup ambientCG [NV §4].

## 7. Acessibilidade e localização

- Lama × água × ponte se distinguem por forma/relevo e pelo plano de água (§175), não só por matiz — sinal mantido p/ daltonismo.
- Jogador/props sobre a lama com contraste gráfico ≥3:1 (síntese §7.3), conferido no screenshot do §8.
- Escala 200% de UI não se aplica; HUD intacto.
- pt-BR nos nomes; glossário na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] PNGs do §3 em 512×512² (1024 só justificado), sem ICC; bytes no manifesto.
- [ ] Raster-QA `--expect-size 512x512` + contact-sheet 3×3.
- [ ] Emenda 3×3 sem descontinuidade visível em escala nativa/mínima (limiar do spike **[NV]**).
- [ ] **Teste cubo 3×3 no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`): lama lê como margem úmida; zonas lisas brilham sem virar espelho; ao lado do plano de água (175), a transição lama→água não tem degrau de cor evidente.
- [ ] Espaços de cor (§4); B=0 onde empacado.
- [ ] Manifesto + licença antes do commit; bytes no teto de Texturas (síntese §11.3).

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** `brown_mud_02` pode vir seca demais (sem leitura de Delta) ou o `rough` sem contraste. **Mitigação:** julgar no cubo ao lado da água (175); se falhar, backup ambientCG `Ground109` [EV §4 — adequação **[NV]**] ou o slug irmão `brown_mud` (existência nos mesmos moldes verificada na mesma API [EV: `https://api.polyhaven.com/files/brown_mud` — `Diffuse/nor_gl/Rough` 1k–8k]).
- **Pendências [NV]:** sampler/repeat + KTX2 (spike); inspeção visual.
- Fallback: `CORES_TERRENO` procedural; nunca textura sem licença arquivada.
