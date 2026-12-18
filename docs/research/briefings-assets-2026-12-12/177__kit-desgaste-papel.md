# 177 — Kit de desgaste de papel p/ cartazes (produção própria, Krita)

> Briefing executável. Termos glossados na 1ª ocorrência: **overlay** (camada sobreposta: desgaste desenhado sobre o cartaz), **alpha** (transparência), **padding** (margem vazia de proteção), **decal** (adesivo gráfico sobre superfície), **seam** (emenda — aqui não se aplica: overlays não repetem).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 177__kit-desgaste-papel |
| Asset (pt-BR) | Kit de desgaste de papel (overlays com alpha) p/ cartazes — vinco, umidade, rasgo, fita, sujeira |
| Categoria | 2d |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P1 (apoia cartazes COM/CORP da síntese §8.2) |
| Depende de (IDs) | 176 (mesmo pipeline Krita/alpha/padding); templates de cartaz 178–189 (consomem o kit) |
| Bloqueia (IDs) | cartazes/panfletos 178–189 (§8.2: “kit único de desgaste em Krita: vinco, umidade, rasgo, fita”) |
| Impacto no jogador | identidade da Propaganda (mecânica visual) + legibilidade do texto do cartaz |
| Esforço estimado | S — 8 overlays simples sobre o master de papel; o cuidado é não cobrir o texto (§2) |
| Estado no repo hoje | ausente — nenhum cartaz-textura embarcado; HUD é texto em código sem assets raster (síntese §7.1) |

## 1. Objetivo e papel no jogo

Desgaste físico dos cartazes da Propaganda (síntese §8.2): lambe-lambe colado na parede que o jogador lê — chamado, assembleia, aviso oficial — nos estados intacta/disputada/libertada. O kit dá vinco, umidade, rasgo e fita **sem tocar no texto**: o desgaste é do papel, a informação continua legível.

A mecânica ligada é a Propaganda do sim (conversão de súditos, dano reversível 90 ticks): o cartaz como objeto no mundo precisa de `alt_text` no manifesto + mesma frase no HUD/log (síntese §8.2) — este kit **não** carrega texto (§2).

Ausente: cartazes novos demais, sem história material (fallback: cartaz limpo — aceitável, nunca ilegível).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta:** a do papel de cada template (178–189): Comuna quente/manual × Corporação fria/ordenada (síntese §8.2). Os overlays são **neutros** (escurecer, clarear, rasgar) e tingem-se pelo papel sob eles — nenhum overlay pinta cor de facção.
- **LOCKS:** nenhum overlay cobre área de texto com alpha >40% nem rasga através de linha de texto; vinco pode cruzar o papel, nunca apagar palavra; o desgaste lê como **uso/tempo/colagem**, não como censura deliberada sobre o conteúdo (rasgo apoliticamente posicionado, sempre em margem/canto — decisão registrada por overlay no manifesto).
- **EXCLUDES:** texto em IA (produção manual Krita, §5), palimpsesto de texto apagado legível, símbolo/marca real, rosto/foto embutida, fantasia (papel “mágico” brilhante), rasgo que simule censura a grupo protegido — o apagamento político, quando o design quiser, é decisão de conteúdo dos templates (178–189), não deste kit.

## 3. Entregáveis (lista fechada)

Oito PNGs RGBA **512×724²** (proporção A4 vertical; arte com **padding ≥24 px de alpha 0** nas bordas onde a peça não é de borda — ver §4), pensados p/ compor sobre os masters A4/A3:

1. `desgaste-papel/vinco-diagonal.png` — vinco diagonal suave (dobra de transporte).
2. `desgaste-papel/vinco-vertical.png` — vinco vertical de dobra dupla.
3. `desgaste-papel/umidade-borda-inferior.png` — umidade subindo da base (mancha + halo).
4. `desgaste-papel/umidade-canto.png` — umidade de canto (goteira/colagem molhada).
5. `desgaste-papel/rasgo-canto.png` — canto rasgado/dobrado (margem, nunca texto).
6. `desgaste-papel/rasgo-meio-inferior.png` — rasgo curto na zona inferior sem texto.
7. `desgaste-papel/fita-topo.png` — fita adesiva fosca nos dois topos (2 faixas na mesma peça).
8. `desgaste-papel/sujeira-dobras.png` — sujeira geral leve de dobras/bordas (grau baixo, uso “disputada”).

Uso primário: **bake** no master do cartaz em Krita (síntese §8.2: templates no Inkscape servem o texto vivo; o PNG 2× final recebe este kit) — o overlay embarcado como plano é só o fallback §9. Masters `.kra` fora do pacote. Nenhum mapa derivado (`nor_gl`/`rough`) no kit.

## 4. Especificações técnicas

- **Produção própria:** nada de fonte CC0/decal de terceiro (síntese §8.1 marca decal ambientCG **[NV item]** — fora deste bloco, como no 176).
- **Canvas/alpha:** PNG RGBA 512×724, sRGB, **sem ICC** (§11.2 da síntese). Padding: ≥24 px de alpha 0 em todas as bordas **exceto** nas peças conceitualmente de borda (`umidade-borda-inferior`, `umidade-canto`, `rasgo-canto`, `fita-topo`), onde a arte **toca a borda pretendida** e o padding exigido é de ≥8 px de alpha 0 nas outras três bordas — declarado por peça no manifesto p/ o QA medir (§8). Alpha sobre área de texto projetada (A4 com margens dos templates 178–189): ≤40% (LOCK §2 — conferir com grade de texto sobreposta, §8).
- **Tamanho físico de referência:** A4 (0,210 m × 0,297 m) no plano; em A2 lambe (0,420 × 0,594 m), a mesma peça escala 2× — agradável só se o grão acompanhar (registrar o fator por uso; refazer em canvas maior é decisão dos templates, não arquivo novo silencioso).
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: no modo bake, o desgaste já está no PNG do cartaz → `base_color_texture` sRGB (cor final = `base_color × textura`) [EV]. No modo plano-fallback: mesmo campo + campo `alpha_mode` (modo de blend por alpha) [EV campo presente]; variante exata do enum e `depth_bias` p/ afastar do plano do cartaz: **[NV]** (spike 003–007; síntese §8.1: plano fino, não `ForwardDecal` no MVP). Sem normais/rugosidade.
- **Texto nunca rasterizado pelo kit:** letra é dos templates (§8.2, `<text>` vivo no Inkscape); este PNG é só desgaste (Lock §2).
- **Dessaturação:** overlays já nascem neutros (§2); sujeira/umidade em cinza-marrom dessaturado, nunca saturado.

## 5. Caminho de produção

1. Krita (versão no manifesto): camada de arte por peça em canvas 512×724 RGBA; pincéis padrão/próprios — pacote de terceiros só com licença registrada por pincel, senão sai **[NV: bundles não verificados]**.
2. Grade de texto A4 sobreposta ao pintar: validar visualmente os LOCKS do §2 (alpha ≤40% sobre texto; rasgo só em margem/zona inferior vazia).
3. Empenhar? Não: exportar PNG RGBA; master `.kra` fora do pacote (`tools/originals/desgaste-papel/`).
4. Raster-QA (§8) + bake-teste num cartaz-modelo (template COM-1 de 178–189 quando existir; antes disso, cartaz-modelo temporário).
5. Manifesto (§6). Greybox: cartaz limpo sem kit.

## 6. Licença e proveniência (ação obrigatória)

- **Licença:** autoria própria (original em Krita, §5) — `licenca_spdx` conforme a política de assets do repo **[NV até apontada no manifesto]**, como no 176.
- **Manifesto** (§11.1 da síntese) por peça: `id, caminho, tipo=overlay-papel, estado, licenca_spdx, fonte_url: n/a (produção própria), autor, data_de_producao, sha256, bytes, restricoes, tecnico{textura_max:724, alpha:true, padding_px por peça §4, area_texto_alpha_max:0.40}, verificacao{raster-QA, em-engine, aprovado_por}` + ferramenta/versão e pincéis.
- Pincel de terceiro usado = snapshot da licença dele em `LICENSES/` antes do commit (síntese §11.2) ou remoção do pincel.
- **Pendências [NV]:** política SPDX de assets próprios; licença de pincéis extras (evitar).

## 7. Acessibilidade e localização

- Cartaz com informação carrega `alt_text` no manifesto + mesma frase no HUD/log (síntese §8.2) — o desgaste **não pode** ser a única diferença entre estados (intacta/disputada/libertada se lê também pelo texto/estado no HUD).
- Legibilidade: texto do cartaz mantém ≥4,5:1 sobre o papel já desgastado (WCAG pela síntese §7.3) — medir no bake-teste (§8), nunca presumir.
- Daltonismo: estados do cartaz não dependem só de cor de mancha de umidade; forma do rasgo/vinco é redundante.
- pt-BR: nada de texto nas peças; termos glossados na 1ª ocorrência (cabeçalho).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 8 PNGs RGBA 512×724 do §3, sem ICC; bytes no manifesto.
- [ ] Raster-QA `--expect-size 512x724 --require-alpha` + **medição de padding por peça** conforme §4 (peças de borda conceitual: conferir a exceção declarada, não “corrigir” sem registrar).
- [ ] **Grade de texto:** sobrepor a grade A4 dos templates — alpha ≤40% sobre qualquer área de texto; nenhum rasgo cruzando linha de texto (LOCK §2) — evidência: captura da composição arquivada.
- [ ] Bake-teste em cartaz-modelo + **teste no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`): lambe lê como papel colado (plano fino, sem caixa de alpha visível); texto legível em escala nativa de jogo.
- [ ] Nenhum texto/símbolo/marca nas peças (revisão visual).
- [ ] Manifesto (§6) antes do commit; masters `.kra` fora do pacote referenciados.

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** overlay “perfeito demais” repetido em todo cartaz vira carimbo visível → variar rotação/escala/fator no bake dos templates (178–189); peça nova só com registro.
- **Risco:** `alpha_mode`/`depth_bias` do plano-fallback **[NV]** (spike) → o bake (modo primário) não depende disso; plano só entra se o spike aprovar.
- **Pendência [NV]:** templates finais (A3/A2/A4) de 178–189 — a grade de texto definitiva pode apertar o LOCK de 40%; havendo conflito, o texto vence e o overlay muda.
- Fallback: cartaz limpo (sem kit); nunca overlay que apague informação.
