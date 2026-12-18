# 084 — Vegetação da Floresta: árvores, arbustos e grama

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1.2 (Rota Superior), GDD §§8.2, 13;
> cliente atual (árvores procedurais de cone). **[EV]** com URL; **[NV]** não verificado.
> Tris por modelo dentro de zip = **[NV auditoria]** pós-download.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 084__vegetacao-floresta-arvores-arbustos |
| Asset (pt-BR) | Kit de vegetação low-poly: árvore folhosa ×3, conífera, arbusto, samambaia, tufos de grama, junco/taboa, árvore morta/tronco/toco |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P0 (núcleo da Floresta) / P1 (mortos e variações finas) |
| Depende de | 001 (direção de arte), 003 (manifesto/pipeline), 080 (platô) |
| Bloqueia | 086 (acessórios dependem da leitura da mata), 095 (dressing convive com a vegetação); 087–094 reusam o kit |
| Impacto no jogador | imersão + legibilidade: mata densa marca a Floresta como “solidão vigiada” (GDD §5.4) e esconde/mostra rotas de busca |
| Esforço estimado | M — curadoria/auditoria de subconjunto CC0 + normalização; modelar do zero só o que faltar |
| Estado no repo hoje | existe procedural rudimentar — 3 árvores por ilha (tronco cilíndrico de 5 lados + copa cônica de 6 lados) e nenhum arbusto/grama/junco em `decorar_ilha`/`criar_arvore` |

## 1. Objetivo e papel no jogo

A Ilha da Floresta é o primeiro desafio da Rota Superior (GDD §8.2/§8.5): madeira, alimentos, abrigos e animais selvagens, com busca de peças em raio de 120 m. A vegetação é a linguagem visual dessa ilha — copa que cobre a visão de patrulha, arbusto que marca margem, grama que quebra o platô. Na Montanha, a mesma família aparece rala (coníferas, arbusto seco); no Vale, vento e grama alta (GDD §8.2 `[HIPÓTESE]`).

Se ausente, vale a árvore-cone atual: 12 árvores idênticas repetidas nas 4 ilhas greybox, sem arbusto, sem margem vegetada, sem diferença Floresta×Montanha.

## 2. Direção

- **Silhueta (LOCK):** copas facetadas grandes e legíveis (folhosa arredondada, conífera triangular); tronco curto e grosso visível; nada de folhagem fina/fotorrealista. Grupo de árvores nunca forma “parede” que esconda o avatar: copas altas, troncos visíveis.
- **Paleta (LOCK):** família verde-água/terracota/cinza-pedra (GDD §13.3 `[HIPÓTESE]`), dessaturada para não competir com cores de equipe/estado; conífera da Montanha desloca para verde-frio dessaturado; morta/tronco em cinza-marrom.
- **Material (LOCK):** flat/vertex color primeiro (GDD §13.2); atlas de textura só se vier junto de fonte CC0 já auditada e normalizada.
- **EXCLUDES:** sem flores mágicas/brilho, sem samambaia “pré-histórica” decorativa, sem texto/marca; espécime exótica reconhecível (palmeira de praia, cacto) não entra na Floresta temperada do GDD — só se um módulo futuro pedir.

## 3. Entregáveis (lista fechada)

Núcleo P0 (1 GLB cada, origem no chão, escala em metros **[NV]** até 080):

1. `veg/arvore_folhosa_a.glb` — folhosa redonda grande.
2. `veg/arvore_folhosa_b.glb` — folhosa alta/estreita.
3. `veg/arvore_folhosa_c.glb` — folhosa larga/baixa (sombra de rota).
4. `veg/conifera_a.glb` — pinheiro/conífera clássica (Montanha e borda da Floresta).
5. `veg/conifera_b.glb` — conífera esguia.
6. `veg/arbusto_a.glb` — arbusto verde.
7. `veg/arbusto_seco.glb` — arbusto seco (Montanha/vale).
8. `veg/samambaia.glb` — samambaia de margem/úmido.
9. `veg/tufo_grama_a.glb` — tufo de grama (instanciado em massa).
10. `veg/tufo_grama_b.glb` — tufo alto (Vale/vento).
11. `veg/junco_taboa.glb` — junco/taboa de margem de rio (com o 082).

P1 (mesma família):

12. `veg/arvore_morta.glb` — árvore morta sem copa.
13. `veg/tronco_caido.glb` — tronco caído no chão.
14. `veg/toco.glb` — toco com raiz aparente.

Colocação (não é modelo, é regra de arranjo): densidade por ilha — Floresta densa nas bordas e rala no centro de coleta; Montanha só conífera+arbusto seco; Vale grama alta + folhosa esparsa. Números por ilha = **[NV]** até mapa final.

## 4. Especificações técnicas

- **Arquétipo da síntese:** `A-Veg` ≤800 tris por peça (folhosas/coníferas no teto; tufos/grmas bem abaixo).
- **Formato Bevy 0.20.1:** GLB único Y-up, origem no chão, sem Draco/meshopt/quantização/extensões de textura glTF — tabela `bevy_gltf` **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin `=0.20.1`, **[NV]**). Se o GLB trouxer atlas, PNG/JPEG embutido ≤2048² (teto GDD §14.1).
- **Instancing/desenho repetido [NV]:** a página do Scitizia recomenda instancing com variação de rotação/escala 0,8–1,3 por cópia **[EV]** https://kkyqr.itch.io/scitizia-nature-64 , mas a extensão `EXT_mesh_gpu_instancing` consta como não suportada no `bevy_gltf` **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ — o caminho na 0.20.1 (cópias `Mesh3d` vs. API de instancing da engine) é **[NV]** spike 003–007.
- **Pivot/nomes:** origem no pé da planta; nós nomeados ASCII estáveis se houver partes (tronco/copa) separadas **[NV]** necessidade — preferir peça única.

## 5. Caminho de produção

Fontes primárias verificadas ao vivo (EN + PT-BR + ES; a página do Scitizia traz as três línguas **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ):

1. **Kenney Nature Kit** — “CC0 License, 330 assets”, tags nature/tree/rock/foliage **[EV]** https://kenney.nl/assets/nature-kit . Recorte: folhosas/coníferas/arbustos/grama. Nomes e tris por modelo no zip = **[NV auditoria]**.
2. **KayKit Forest Nature Pack — tier FREE** — FREE com “100+ models of trees, rocks, bushes, and grass”, CC0, arquivos `.FBX/.GLTF/.OBJ`, atlas gradiente único 1024×1024 (redutível a 128×128) **[EV]** https://kaylousberg.itch.io/kaykit-forest . O tier EXTRA (pago) adiciona terreno modular/cores — fora deste recorte sem decisão de compra. Tris por modelo = **[NV auditoria]**.
3. **Scitizia Nature 64 (kkyqr)** — CC0 1.0, GLB em metros/Y-up; a página lista 11 árvores (inclui *dead tree*) e 10 de arbustos/grama/juncos/pedras, com vertex colors e texturas 64×64 px raspadas ao cinza **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; repositório GitHub com licença CC0 declarada **[EV]** https://github.com/kayquer/scitizia-natureza-64 . A página publica faixa do pacote (12–4.650 tris/modelo, maioria <200) **[EV]** — a contagem da peça escolhida por nós continua **[NV auditoria]**.
4. **Poly Pizza por modelo (só se faltar silhueta):** licença por modelo na página do download **[EV]** https://poly.pizza/m/QN3Ru02ayU (exemplo CC0 de árvore Kenney) e termos https://poly.pizza/docs/tos **[EV]** (sem scraping/treino de IA). Badge por modelo = **[NV]** até abrir a página exata.
5. Normalização em Blender: escala/pivô, simplificação ao teto A-Veg, material flat/vertex color único; greybox = árvore-cone atual até a troca.

Quaternius entra só kit a kit marcado CC0 (síntese §0.4); mistura CC0×QAL por kit é **[NV]** jurídico — não importar por presunção.

## 6. Licença e proveniência

- Kenney: CC0 na página do detentor **[EV]** https://kenney.nl/assets/nature-kit — arquivar `LICENSE` do download (a página de suporte declara CC0 e atribuição não exigida **[EV]** https://kenney.nl/support , via busca viva).
- KayKit FREE: CC0 v1.0 Universal, “no attribution required” **[EV]** https://kaylousberg.itch.io/kaykit-forest — somente o download FREE (6,1 MB na página **[EV]**) sem compra.
- Scitizia: CC0 1.0 na página/itc.io e no GitHub **[EV]** (URLs acima); cada parte do download traz `LICENSE`/`CITATION.cff`/`catalogo.json` segundo a página **[EV]** — arquivar o `LICENSE` usado.
- Poly Pizza: por modelo, com badge na página **[EV]**; CC-BY só com crédito no manifesto; BY-SA/NC/ND fora.
- Manifesto por arquivo (§11 da síntese): fonte_url, autor, data, sha256, bytes, tris medidos, sprite/textura máxima. Crédito opcional a Kenney/Kay Lousberg/Kayque Rotondo é bem-vindo, não exigido nos CC0 acima.

## 7. Acessibilidade e localização

- Vegetação nunca é o único sinal de rota/estado: conífera (Montanha) × folhosa (Floresta) diferem também por **silhueta**, não só por verde mais frio — seguro para daltonismo.
- Copas não podem esconder avatar/PNJ/ponto de coleta na câmera normal: copa alta + tronco visível é LOCK de colocação; validar em captura.
- Sem texto nas peças; placa/sinal de margem é de 081/UI. Termos estrangeiros dos pacotes (nomes internos EN) são glossados no catálogo do manifesto, não no jogo.

## 8. QA — critérios de aceitação

- [ ] Cada peça ≤800 tris medidos no GLB final aprovado; nenhuma peça acima do teto por “veio do pacote assim”.
- [ ] glTF-Validator limpo; zero extensões proibidas; pivô no chão conferido em cena de teste.
- [ ] Contact sheet (folha de contato) das 11 peças P0 em escala de jogo, lado a lado com a árvore-cone atual — leitura de silhueta aprovada.
- [ ] Arranjo-teste da Floresta: centro de coleta legível, margens com junco, Montanha com coníferas ralas — capturas em resolução nativa.
- [ ] Manifesto completo por arquivo, com snapshot de licença datado.

## 9. Riscos, alternativas e pendências [NV]

- **[NV auditoria]** inventário peça a peça dos três zips (nomes internos, tris, tamanhos, quais folhosas existem de fato no FREE do KayKit) — a maior incerteza deste briefing.
- **[NV]** instancing na 0.20.1 (ver §4): *fallback* aceitável é cópias `Mesh3d` com poucos modelos compartilhados; o custo em draw calls é **[NV]** medição.
- Mistura de três estilos (flat Kenney × atlas KayKit × vertex-color 64-bit Scitizia) exige normalização de material/paleta; alternativa é escolher **um** fornecedor principal por família (ex.: KayKit FREE para árvores, Scitizia só para junco/morta).
- Escala final (080) pode obrigar reescala uniforme de todas as peças — registrar o fator no manifesto em vez de reeditar malha.
