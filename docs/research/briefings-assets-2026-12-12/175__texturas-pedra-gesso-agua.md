# 175 — Texturas de pedra, gesso e água rasa (três conjuntos)

> Briefing executável. Termos glossados na 1ª ocorrência: **diffuse** (difusa/albedo), **normal map** (mapa de normais), **roughness** (rugosidade), **tile** (repetição), **seam** (emenda), **prompt** (instrução de geração de imagem), **height→normal** (conversão de mapa de altura em normais).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 175__texturas-pedra-gesso-agua |
| Asset (pt-BR) | Três conjuntos: pedra de talude, gesso da Ilha Central e água rasa gerada — cada um difusa + normais + rugosidade, 512² |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P1 (§8.1 da síntese: “Pedra/talude, gesso Ilha Central, água rasa”) |
| Depende de (IDs) | spike de textura Bevy 0.20.1 (bloco 003–007; ID específico [NV]); 170–174 (pipeline comum); 174 (margem lama×água) |
| Bloqueia (IDs) | ambiente 080–095 (taludes, Ilha Central, Delta/poças) |
| Impacto no jogador | identidade da Ilha Central (gesso) + leitura de travessia (pedra × água) |
| Esforço estimado | M — pedra/gesso são S cada; a água é M sozinha (geração única + reparo de emenda + derivação de mapas, §5) |
| Estado no repo hoje | existe procedural — cliente sem texturas (`crates/cliente/src/main.rs:6`); talude já é material separado chapado (`material_talude`, `:441`); Ilha Central em greybox (GDD §13.3 nota) |

## 1. Objetivo e papel no jogo

Três superfícies de assinatura: **pedra** nos taludes que separam ilhas/níveis; **gesso** neutro da Ilha Central (paleta ainda [HIPÓTESE] no GDD §13.3 — ver §2); **água rasa** do Delta e das poças (plano sobre a lama do 174).

O jogador lê o objetivo final da partida também pela matéria: gesso claro e neutro no centro, dominado no último segundo pela cor da equipe que ativa (§8 do GDD decide; aqui só se entrega a superfície neutra).

Ausente: talude/gesso/água chapados procedurais; a Ilha Central perde a única superfície que é “dela” (fallback greybox).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE] (GDD §13.3):** pedra → cinza-pedra (família da Floresta, §173, sem copiar o verde); gesso → “paleta neutra de gesso”, cor da equipe só no último segundo por material/tintura de cena, **não** pintada na textura; água → azul de água rasa do Delta, dessaturado p/ não gritar sobre a lama (174).
- **LOCKS (os três):** repetir sem emenda; sem luz embutida (nada de sombra de foto no albedo); pedra sem junta de alvenaria fingida (talude é rocha, não muro — decisão de geometria); gesso sem rachadura com “danos de gameplay”; água sem espuma figurativa, lixo ou reflexo de objeto (reflexo vem da cena/luz, não da textura).
- **EXCLUDES:** texto em IA — inclusive **proibido na geração da água** (§5: nada de texto, marca d’água, assinatura); marca real; artista vivo como referência (“estilo X”); fantasia (água mágica brilhante, gesso “sagrado” com halo). Grupo ≥2 em cenas de tomada (síntese §8) não se aplica a textura de superfície.

## 3. Entregáveis (lista fechada)

**Pedra (talude) — fonte CC0:**
1. `texturas/pedra-talude/pedra-talude_diff_512.png` — difusa dessaturada, sRGB.
2. `texturas/pedra-talude/pedra-talude_nor_gl_512.png` — normais OpenGL, linear.
3. `texturas/pedra-talude/pedra-talude_rough_512.png` — rugosidade-fonte; derivado `pedra-talude_metallic_roughness_512.png` (G, B=0) se o spike exigir (§4).

**Gesso (Ilha Central) — fonte CC0:**
4. `texturas/gesso-ilha-central/gesso_diff_512.png` — difusa dessaturada (quase neutra), sRGB.
5. `texturas/gesso-ilha-central/gesso_nor_gl_512.png` — normais OpenGL, linear.
6. `texturas/gesso-ilha-central/gesso_rough_512.png` — idem item 3 (`gesso_metallic_roughness_512.png`).

**Água rasa — geração única + derivação (§5):**
7. `texturas/agua-rasa/agua-rasa_diff_512.png` — difusa dessaturada derivada da geração aprovada, sRGB.
8. `texturas/agua-rasa/agua-rasa_nor_gl_512.png` — normais onduladas derivadas (altura→normais), linear.
9. `texturas/agua-rasa/agua-rasa_rough_512.png` — rugosidade-fonte derivada (baixa e uniforme, com variação leve), linear; empacotado `agua-rasa_metallic_roughness_512.png` (B=0) se o spike exigir.
10. Master da geração (1024²) + prompt exato + ferramenta/modelo e data — **fora do pacote**, referenciados no manifesto (§6). Nenhum 4K/8K em lugar nenhum.
11. Manifesto (§6) + snapshots de licença (§6) + captura do teste 3×3 de **cada** conjunto (§8).

## 4. Especificações técnicas

- **Pedra — fonte verificada:** slug Poly Haven `rock_surface` [EV: `https://api.polyhaven.com/files/rock_surface`, 2026-12-12 — `Diffuse`/`nor_gl`/`Rough` em 1k–16k; 1K JPG: difusa 886.291 bytes, `nor_gl` 1.152.344 bytes, rugosidade 642.680 bytes]. Página **[NV]** (confirmar na descarga).
- **Gesso — fonte verificada:** slug Poly Haven `white_plaster_rough_01` [EV: `https://api.polyhaven.com/files/white_plaster_rough_01`, 2026-12-12 — `Diffuse`/`nor_gl`/`Rough` em 1k–8k; 1K JPG: difusa 628.421 bytes, `nor_gl` 384.190 bytes, rugosidade 594.450 bytes]. **Atenção:** conferir W×H (largura × altura) da difusa descarregada antes do descenso — **[NV]** até o download; se vier não-quadrada, recortar quadrado central **só se** a emenda do §8 passar, e registrar.
- **Licenças das duas fontes:** CC0 [EV: `https://polyhaven.com/license`]. Backups ambientCG CC0 verificados via API [EV: `https://ambientcg.com/api/v3/assets?q=rock&type=material&limit=3&include=downloads,maps,title` → `Rock064`; `q=plaster` → `Plaster001` — com `https://docs.ambientcg.com/license`]. Normal ambientCG GL/DX **[NV]**.
- **Água — sem fonte fotográfica:** a busca de slugs de textura de água em Poly Haven não retornou conjunto PBR de superfície de água utilizável nesta sessão **[NV — ausência registrada; não afirmar slug]**. Por isso a síntese manda **gerar** (“água rasa (gerar+costurar seam)”, §8.1). A geração é a **única geração de imagem de todo este bloco** (§5): gera-se a difusa-alvo; `nor_gl` e `rough` são **derivados**, nunca gerados em chamadas separadas (mapas gerados independentemente desalinham).
- **Embarque (os três conjuntos):** PNG 512×512² por mapa (fontes: 1K descendido; água: master 1024 gerado → 512); teto §8.1 = 512–1024², nunca 4K/8K; sem ICC (síntese §11.2); PNG→GLB/KTX2 **[NV]** (spike 003–007).
- **Tile em metros:** pedra **2,0 m × 2,0 m**; gesso **2,0 m × 2,0 m**; água **2,0 m × 2,0 m** (plano do Delta/poças; poça = mesmo material em plano menor/elíptico, sem arquivo novo).
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: difusas sRGB → `base_color_texture` (`base_color × textura`; branco mostra a textura, outra cor tinge — é assim que a cor da equipe domina o gesso no último segundo, sem tocar na textura) [EV]; `nor_gl` lineares (`is_srgb=false`, exemplo oficial na doc) [EV], sem `flip_normal_map_y` [EV], tangentes via `Mesh::generate_tangents` [EV]; rugosidades via `metallic_roughness_texture` (G/B; escalares 1,0 p/ valer a textura) [EV] — B=0 nos três (nenhum é metal). Água: `perceptual_roughness` efetivo baixo via G; transparência/animação de superfície são **fora de escopo** aqui (material opaco raso; shader próprio é **[NV]** e pertence ao spike de partículas/água, bloco 003–007).
- **Dessaturação p/ paleta [HIPÓTESE]:** pedra → cinza-pedra; gesso → dessaturação quase total (neutro); água → dessaturar o azul até o “azul de água rasa” do §2 (julgar lado a lado com a lama 174).

## 5. Caminho de produção

**Pedra e gesso:** como 170 — descarregar só o 1K da API [EV §4], dessaturar, descender a 512², empacotar `rough` (B=0). Gesso: conferir dimensão (§4) antes de tudo.

**Água — geração única (prompt-brief completo).** Regras da skill `image` (só p/ este prompt): fórmula Assunto + Contexto + Estilo + Luz + Composição + Técnico; prompt específico e curto (40–80 palavras — modelos perdem foco acima disso); declarar dimensões/aspecto; nunca pedir texto. Regras da skill `create-game-assets`: gerar é **rascunho**, não entrega — dimensions/seam/alpha se normalizam e se testam antes de aprovar; nunca confiar na saída crua.

Prompt (copiar como está; EN porque os modelos respondem melhor em EN — registrar o texto exato no manifesto):

```text
ROLE/PURPOSE: tileable PBR base-color texture for a shallow delta water plane in a low-poly game.
SUBJECT: murky shallow water surface seen straight from above, gentle ripples, faint sandy bottom showing through, no objects.
VIEW: orthographic top-down, full-frame surface filling the entire square frame edge to edge.
ART DIRECTION: muted blue-green shallows desaturated toward swamp green, soft diffuse daylight, no shadows, no vignette, no horizon.
TECHNICAL OUTPUT: square 1:1, 1024x1024, edge-to-edge texture, no border, no foam shapes, no reflections of objects.
LOCKS: even surface brightness across the frame, ripple scale uniform, no focal point.
EXCLUDE: text, letters, watermark, signature, logo, people, animals, plants poking out, boats, shoreline, sky, sparkle glints, magical glow, photorealistic splash crowns.
```

Parâmetros de geração a registrar: ferramenta/modelo exato **[NV até a sessão de geração]**, 1024×1024, 1 imagem-candidata **aprovada como master** (descartes fora do pacote, nunca embarcados). Não gerar variações “pra escolher no fim” embarcado — uma master aprovada, o resto é derivação.

**Reparo de emenda (obrigatório — modelo de imagem não gera tileável garantido):**
1. Teste 3×3 da master bruta; documentar onde quebra.
2. Reparo clássico de deslocamento (offset-wrap): deslocar a imagem em 50% × 50% (toroidal), selar a cruz central com clonagem/hemisfério suave em editor raster, deslocar de volta — a emenda nova nasce onde já havia conteúdo contínuo.
3. Repetir o teste 3×3 até a cruz sumir em escala nativa e na distância mínima; se sobrar marca, abaixar o contraste local da ondulação (dessaturar/achatar) em vez de inventar pintura nova.
4. Derivar os mapas **depois** do reparo: altura (luminância/ondulação) → `nor_gl` (conversão height→normal; ferramenta/versão **[NV]** — registrar); `rough` = mapa grayscale baixo (base ~0.15–0.25) com a mesma variação da altura, pintado por derivação, não geração.
5. Descender 1024→512 (difusa dessaturada §2; normais/rugosidade linear), empacotar `metallic_roughness` (B=0).
6. Raster-QA + teste no cliente (§8) comparando com a lama (174).

Greybox provisório até aprovar: pedra/gesso chapados atuais; água = plano de cor chapada (§13.3 azul dessaturado) sem relevo.

## 6. Licença e proveniência (ação obrigatória)

- Pedra/gesso: CC0 [EV: `https://polyhaven.com/license`]; backups ambientCG CC0 [EV: `https://docs.ambientcg.com/license` §4].
- **Água (gerada):** registrar no manifesto, por arquivo: ferramenta/modelo, data, **prompt exato do §5**, master aprovado (hash), derivações (reparo de emenda, height→normal, empacotamento) com ferramenta/versão de cada passo. Essa ficha é o que responde à seção de IA gerativa do Content Survey da Steam [EV: `https://partner.steamgames.com/doc/gettingstarted/contentsurvey` — referência da skill de proveniência; texto da página **[NV nesta sessão]**]. Termos da ferramenta geradora **[NV]** — guardar snapshot dos termos vigentes na data da geração em `LICENSES/`; se os termos não permitirem o uso/embarque pretendido, **não embarcar** e trocar de ferramenta (decisão humana, §9).
- Snapshots datados das licenças CC0 (2026-12-12) em `assets/LICENSES/` antes de copiar p/ `git` (síntese §11.2).
- Manifesto (§11.1 da síntese) por arquivo (11 itens do §3): `id, caminho, tipo, estado, licenca_spdx (CC0-1.0 ou ‘gerada — ver ficha’), fonte_url/prompt, autor, data_aquisicao/geracao, sha256 (fonte/master + derivado), bytes, restricoes, tecnico{textura_max:512, alpha:não}, verificacao{raster-QA, em-engine, aprovado_por}`.
- Não embarcar previews/logotipos Poly Haven (fora do CC0) [EV: `https://polyhaven.com/license`].
- **Pendências [NV]:** inspeção visual dos downloads; dimensão do gesso (§4); termos da ferramenta de geração.

## 7. Acessibilidade e localização

- Gesso neutro é propositalmente [HIPÓTESE] de fundo: a cor da equipe (último segundo) entra por tintura de material/cena — garantir que esse estado final **não** seja só cor: manter forma do banner/HUD do objetivo como sinal redundante (síntese §7.3, daltonismo só troca paleta).
- Água × lama × pedra distinguíveis por relevo/brilho além do matiz (daltonismo); contraste de jogador/props ≥3:1 sobre os três fundos, conferido no §8.
- Escala 200% de UI não se aplica; HUD intacto.
- pt-BR nos nomes; termos (`prompt`, `height→normal`, `seam`) glossados na 1ª ocorrência (§5).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 9 PNGs de embarque do §3 em 512×512² (1024 só justificado), sem ICC; masters (1K CC0 / 1024 gerado) só fora do pacote.
- [ ] Raster-QA dos 9 (`--expect-size 512x512`): **sem alpha** (superfícies opacas — alpha presente = artefato da geração/download, rejeitar); contact-sheets 3×3 dos três conjuntos.
- [ ] **Emenda:** 3×3 sem descontinuidade visível p/ os três conjuntos (água: repetir o teste 3×3 já na master reparada do §5 e **de novo** após o descenso — o resumo pode reabrir a cruz). Limiar numérico: **[NV]** até o spike.
- [ ] **Teste cubo 3×3 no cliente minimizado** p/ cada conjunto (`cargo run -p insurgencia-cliente -- --minimizado`), screenshot nativo: normais não invertidas (tangentes geradas); água com ondulação legível sem “geleia” especular; gesso sem mancha que pareça dano jogável.
- [ ] Cena-margem: lama (174) × água (175) lado a lado sem degrau de cor evidente.
- [ ] Espaços de cor (§4); empacotados com B=0 conferidos.
- [ ] Manifesto completo (§6) — incluindo prompt/ferramenta da água — e snapshots arquivados **antes** do commit; bytes dos 3 conjuntos dentro do teto de Texturas (síntese §11.3).

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** a emenda da água não fecha (marca visível no 3×3) → **alternativa:** abaixar contraste da ondulação (§5.3) ou trocar a master por nova geração única **com registro no manifesto** (continua sendo “a” geração aprovada); nunca embarcar a bruta costurada “no olho”.
- **Risco:** termos da ferramenta de geração incompatíveis **[NV §6]** → trocar de ferramenta ou encomendar (cessão escrita FOSS, template §5) — decisão humana antes de embarcar.
- **Risco:** gesso não-quadrado (§4) → recorte registrado ou backup ambientCG `Plaster001` [EV §4] (normal **[NV]**).
- **Pendências [NV]:** sampler/repeat + KTX2 + shader de água animada (spike 003–007); dimensão do gesso; idioma “paleta neutra” do gesso depende da decisão do §8 do GDD.
- Fallback: materiais chapados atuais (`material_talude` etc.); nada gerado/CC0 embarca sem manifesto + licença/termos arquivados.
