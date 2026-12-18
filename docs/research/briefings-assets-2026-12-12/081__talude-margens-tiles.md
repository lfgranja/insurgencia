# 081 — Talude e margens: blocos de penhasco e tiles de margem

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese `docs/research/2026-12-12-assets-insurgencia.md`
> §1.1 (transversal), GDD §§8 e 13, cliente procedural atual. **[EV]** com URL; **[NV]** não verificado.
> Tris/tamanho por modelo dentro de zip = **[NV auditoria]** pós-download.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 081__talude-margens-tiles |
| Asset (pt-BR) | Talude (parede inclinada da ilha) modular, cantos/diagonais e tiles (peças de 2×2 m) de margem rio/areia/lama/terra |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P0 |
| Depende de | 080 (plataforma), 003 (pipeline/manifesto) |
| Bloqueia | 085 (penhascos completam o talude), 087–094 (margens por rota) |
| Impacto no jogador | legibilidade: separa “ilha alcançável/caminhável” de “parede/água”, orienta entrada em pontes e margens |
| Esforço estimado | M — montar kit modular pequeno a partir de fontes CC0 já curadas + peças originais simples; auditoria de zips é a parte lenta |
| Estado no repo hoje | existe procedural rudimentar — talude único escurecido (cor ×0,55) gerado em `criar_ilha`, um material só, sem cantos, sem tiles de margem, sem água |

## 1. Objetivo e papel no jogo

O talude é a parede entre o platô (080) e a água (082): é ele que impede ler a ilha como “bloco voador sem base” e que marca onde uma ponte provisória ou definitiva pode encostar. Nos mapas do GDD (§8), as ilhas Superior são densas/isoladas (talude de pedra/terra domina), enquanto o Delta (§8.4) troca rocha por lama e margem baixa — por isso o kit precisa de tiles de rio, areia, lama e terra, não só de penhasco.

Sem este asset, vale o talude atual: triângulos escuros derivados da cor do topo, sem leitura de canto nem de margem, e nenhuma distinção entre margem de rio da Floresta e lama do Delta.

## 2. Direção

- **Silhueta (LOCK):** blocos facetados grandes; canto convexo arredondado por facetas, diagonal a 45°, topo com borda de grama/terra e base de pedra. Leitura a distância: penhasco = vertical escura; margem = faixa horizontal clara (areia/lama).
- **Paleta (LOCK):** cinza-pedra + terra no talude; tiles de margem dessaturados (areia clara, lama marrom-acinzentada, terra batida) para não competir com a paleta `[HIPÓTESE]` verde-água/terracota da Floresta (GDD §13.3). Nada de areia saturada “praia de cartão-postal”: sem estereótipo de cenário exótico (GDD §13.5).
- **EXCLUDES:** sem cristal brilhante, sem musgo neon, sem texto/marca; peças de terceiros só entram após auditoria de licença por modelo (ver §6).

## 3. Entregáveis (lista fechada)

Kit modular (cada item 1 arquivo GLB ou 1 gerador procedural equivalente):

1. `talude/bloco_reto.glb` — trecho reto de penhasco (altura de referência da ilha; valor em metros **[NV]** até 080 fixar a escala).
2. `talude/bloco_canto_convexo.glb` — canto externo 90°.
3. `talude/bloco_canto_concavo.glb` — canto interno 90°.
4. `talude/bloco_diagonal45.glb` — diagonal a 45° para contornos irregulares (o contorno atual de 8 lados usa perturbação angular; a diagonal serve às curvas mascaradas).
5. `talude/topo_borda_grama.glb` — faixa de topo que fecha o platô no talude (esconde a emenda 080×081).
6. `talude/base_pedra.glb` — faixa de base submersa/semi-submersa junto à linha d’água.
7. `margem/tile_rio.glb` — margem de rio (pedra+terra), tile 2×2 m.
8. `margem/tile_areia.glb` — margem de areia, tile 2×2 m.
9. `margem/tile_lama.glb` — margem de lama do Delta (base reutilizável; detalhe fino fica nos 087–094).
10. `margem/tile_terra_batida.glb` — terra batida de caminho/encosto, tile 2×2 m.
11. `margem/tile_degrau.glb` — degrau de encosto para ponte (peça de transição platô→ponte; a ponte em si é briefing próprio, 040–051/100–110).

Nomes internos finais de arquivos dentro dos zips-fonte = **[NV auditoria]**; a lista acima é o recorte desejado, não o índice do zip.

## 4. Especificações técnicas

- **Arquétipos da síntese:** `B-Rocha` ≤400 tris para peças pequenas de margem; `C-Mod` modular ≤2.500 tris para blocos de penhasco; `F-Tile` ≤300 tris/tile em tile 2×2 m.
- **Formato Bevy 0.20.1:** GLB Y-up, origem no chão, metros, único arquivo por peça, sem Draco/meshopt/quantização/extensões de textura glTF — tabela do `bevy_gltf` marca essas extensões como não suportadas **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin `=0.20.1`, **[NV]**). Texturas PNG/JPEG embutidas, ≤2048² (teto do GDD §14.1).
- **Emenda com 080 (LOCK):** o topo do bloco encontra o raio da borda do platô sem vão visível; tolerância de emenda = **[NV]** medição em engine.
- **Materiais:** vertex colors ou material flat por peça primeiro (greybox fiel ao GDD §13.2); textura de apoio só nos briefings 170–177.
- **UV/emenda de tile (F-Tile):** tiles de margem devem repetir 3×3 sem costura grosseira; exigência de seam (costura) perfeita é **[NV]** até teste visual.

## 5. Caminho de produção

1. **Kenney Nature Kit** — página oficial marca “CC0 License, 330 assets”, tags *nature/tree/rock/foliage* **[EV]** https://kenney.nl/assets/nature-kit .download via página do detentor; recorte: blocos de terreno/rocha apenas. Tris por modelo dentro do zip = **[NV auditoria]**.
2. **KayKit Forest Nature Pack (tier FREE)** — página oficial: tier FREE com “100+ models of trees, rocks, bushes, and grass”, arquivos `.FBX/.GLTF/.OBJ`, licença CC0, download FREE de 6,1 MB **[EV]** https://kaylousberg.itch.io/kaykit-forest . **Atenção:** o terreno modular completo é do tier EXTRA (pago, US$ 9,99+) na mesma página **[EV]** — não assumir que blocos de talude do EXTRA entram sem decisão de compra; sem compra, peças de talude vêm de Kenney ou são originais.
3. **Scitizia Nature 64 (kkyqr)** — página declara CC0 1.0, GLB, metros/Y-up/origem no chão, e inclui “a 6 m stone retaining wall module” (muro de contenção de pedra) **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; o kit também está no GitHub com licença CC0 declarada **[EV]** https://github.com/kayquer/scitizia-natureza-64 . Tris por arquivo dentro do zip de modelos = **[NV auditoria]** (a página publica faixa/total do pacote, não a auditoria peça a peça feita por nós).
4. Peças que nenhum pacote cobrir com licença limpa (canto côncavo, degrau para ponte) = **originais simples** em Blender ou procedurais no código do cliente, no mesmo estilo facetado.
5. Greybox = talude escuro atual; final = kit acima auditado e normalizado (transforms aplicados, pivô no chão, escala em metros).

Pesquisa feita em EN + PT-BR + ES: as páginas de Scitizia declaram “English · Português (abaixo) · Español (más abajo)” **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; as demais são primárias em EN (Kenney/KayKit), que é a língua da página do detentor. Nenhum blog foi usado como fonte de licença.

## 6. Licença e proveniência

- Kenney Nature Kit: CC0 na página do detentor **[EV]** https://kenney.nl/assets/nature-kit — snapshot datado + `LICENSE` do zip no manifesto.
- KayKit Forest FREE: CC0 declarado na página (“Creative Commons Zero v1.0 Universal”, “no attribution required”) **[EV]** https://kaylousberg.itch.io/kaykit-forest — somente o tier FREE entra sem compra; EXTRA/SOURCE são pagos na mesma página **[EV]** e exigem decisão separada (fora do pacote FOSS salvo cessão/licença arquivada).
- Scitizia Nature 64: CC0 1.0 na página e no GitHub **[EV]** (URLs acima); cada download traz `README.md`, `LICENSE`, `CITATION.cff`, `catalogo.json` segundo a página **[EV]** — arquivar o `LICENSE` específico do download usado.
- **Poly Pizza (se algum bloco vier de lá):** licença é **por modelo**, indicada na página do modelo no download — ex.: modelo “Tree” de Kenney exibe “Public Domain (CC0)” na página **[EV]** https://poly.pizza/m/QN3Ru02ayU ; os termos dizem que quem baixa adere “à licença Creative Commons que se aplicar no momento do download” e proíbem scraping/extração para treino de IA **[EV]** https://poly.pizza/docs/tos . Sem badge CC0/CC-BY legível na página do modelo = fora.
- Campos do manifesto por arquivo (§11 da síntese): `id, caminho, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{triangulos, textura_max}, verificacao{glTF-Validator, em-engine}`.
- Reject no pacote: CC BY-SA, qualquer -NC/-ND, previews de agregador sem licença (síntese §0.4).

## 7. Acessibilidade e localização

- Borda jogável × parede deve ler por **forma + valor** (claro/escuro), nunca só por matiz: margem de areia/terra clara contra talude escuro mantém o contraste para daltonismo (síntese §7.3: gráficos ≥3:1).
- Sem texto nas peças; sinalização de entrada (ponte/margem) é dos briefings de marcadores/UI, sempre com forma+rótulo redundante.
- Nevoa da Montanha (083) não pode apagar a faixa de margem a ponto de a entrada da ilha sumir — a borda clara é o redundante visual; validar com a densidade máxima aprovada do 083.

## 8. QA — critérios de aceitação

- [ ] Cada peça dentro do teto do seu arquétipo (B ≤400 / C ≤2.500 / F ≤300 por tile 2×2 m), contagem feita no arquivo final, não na página do pacote.
- [ ] glTF-Validator sem erros; nenhuma extensão proibida (Draco/meshopt/quantização/BasisU/WebP como extensão glTF).
- [ ] Montagem de teste: anel completo de talude (reto+cantos+diagonal) sem vão visível contra o platô do 080, em captura na escala nativa.
- [ ] Tiles de margem repetidos 3×3 sem costura grosseira nem inversão de escala.
- [ ] Linha no manifesto por arquivo, com snapshot de licença datado em `LICENSES/`.

## 9. Riscos, alternativas e pendências [NV]

- **[NV auditoria]** nomes internos, tris e tamanhos peça a peça nos zips Kenney/KayKit/Scitizia — só após download com manifesto.
- **[NV]** terreno modular do KayKit é tier pago; se a auditoria mostrar que os blocos necessários só existem no EXTRA, a alternativa é Kenney + peças originais — nunca baixar o EXTRA sem registro de compra/licença.
- **[NV]** escala final (080) muda a altura de referência do bloco reto; projetar o kit parametrizável por altura ou aceitar reescala uniforme documentada.
- Risco de estilo: misturar Kenney (flat) + KayKit (atlas gradiente 1024² **[EV]** na página do KayKit) + Scitizia (vertex colors + texturas 64×64 **[EV]** na página do kkyqr) sem normalização de material gera três linguagens no mesmo talude — mitigação: normalizar para flat/vertex color no passe de Blender.
