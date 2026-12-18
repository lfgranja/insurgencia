# 085 — Pedras, penhascos e Montanha

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1.2 (Rota Superior: “rochas/clusters;
> penhasco+caverna (Montanha)”, P1/P0), GDD §8.2 (Montanha: minério, isolamento, neblina), §13;
> cliente atual (rocha-cone). **[EV]** com URL; **[NV]** não verificado; tris em zip = **[NV auditoria]**.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 085__pedras-penhascos-montanha |
| Asset (pt-BR) | Rochas avulsas/clusters, blocos de penhasco montanhosos e boca de caverna da Ilha da Montanha |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P1 (P0 dentro da fatia Montanha) |
| Depende de | 080 (platô), 081 (talude), 001 (direção de arte) |
| Bloqueia | 086 (mirante/acessórios assentam sobre rocha aprovada) |
| Impacto no jogador | legibilidade + identidade: rocha marca a Montanha e quebra de caminho; penhasco fecha o isolamento da ilha |
| Esforço estimado | M — curadoria de subconjunto CC0 + 1–2 peças originais (caverna); auditoria é o gargalo |
| Estado no repo hoje | existe procedural rudimentar — 2 rochas-cone de 5 lados por ilha em `criar_rocha`/`decorar_ilha`; sem cluster, sem penhasco de Montanha, sem caverna |

## 1. Objetivo e papel no jogo

A Ilha da Montanha (GDD §8.2) é “minério, isolamento, neblina”: o segundo degrau da Rota Superior, alcançado após converter a Floresta, recompensa +6 Materiais. O desafio dela são as **3 alavancas** (briefings 042/102–105 — fora daqui, apenas cross-ref). Este asset fornece o palco de pedra: rochas que orientam a travessia do platô, penhascos que fecham a ilha e uma boca de caverna como marco de entrada/leitura — sem conter nenhuma mecânica.

Na Floresta/Vale, as mesmas rochas aparecem esparsas (marco de trilha, quebra de vista). Sem este asset, vale o cone atual: mesma pedra pequena nas 4 ilhas greybox, sem Montanha reconhecível.

## 2. Direção

- **Silhueta (LOCK):** rocha facetada angular (nunca esfera lisa nem cristal); penhasco em blocos verticais grandes com topo irregular; caverna = arco escuro legível emoldurado por pedra, sem interior explorável.
- **Paleta (LOCK):** cinza-pedra dominante (família §13.3: cinza-pedra da Floresta levado ao extremo na Montanha), base quente de terra nos clusters baixos; **minério visível é só mancha fosca** (ocre/ferrugem), sem brilho de “gema”.
- **EXCLUDES:** sem cristal lendário, sem runas/texto na pedra, sem marca real; sem portal “mágico” — a caverna é buraco na rocha, não passagem de fantasia. Nada de alavanca aqui (cross-ref 042/102–105).

## 3. Entregáveis (lista fechada)

Rochas avulsas (arquétipo B):

1. `rocha/rocha_baixa_a.glb` — rocha baixa angular.
2. `rocha/rocha_baixa_b.glb` — rocha baixa alongada.
3. `rocha/rocha_media.glb` — rocha média (quebra de caminho no platô).
4. `rocha/rocha_grande.glb` — rocha grande isolada (marco visual).

Clusters (B, montados de 2–4 rochas em 1 GLB):

5. `rocha/cluster_3pedras.glb` — aglomerado baixo.
6. `rocha/cluster_talude.glb` — aglomerado encostado na base do talude (com 081).

Penhasco/montanha (arquétipo C-Mod):

7. `rocha/penhasco_reto_montanha.glb` — parede de penhasco alta para fechar fundo da ilha.
8. `rocha/penhasco_canto_montanha.glb` — canto de penhasco.
9. `rocha/caverna_boca.glb` — boca de caverna (arco + interior escuro fechado, sem mapa interno).

Nenhum item de minério coletável como prop interativo — mancha de cor na textura/material apenas. Veios de minério como objeto de coleta pertencem aos pontos de coleta (040–051), não aqui.

## 4. Especificações técnicas

- **Arquétipos da síntese:** `B-Rocha` ≤400 tris (avulsas e clusters); `C-Mod` ≤2.500 tris (penhascos e caverna).
- **Formato Bevy 0.20.1:** GLB Y-up, origem no chão, metros; sem Draco/meshopt/quantização/extensões de textura glTF **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin `=0.20.1`, **[NV]**). Texturas PNG embutidas ≤2048².
- **Colisão:** apresentação apenas; colisão real **[NV]** (nenhuma no cliente hoje para pedras decorativas) — não prometer bloqueio de movimento por rocha sem sistema do 080.
- **Interior da caverna:** fundo escuro chapado (material), não geometria interna; sem luz própria.

## 5. Caminho de produção

1. **Kenney Nature Kit** — tags incluem *rock*; “CC0 License, 330 assets” **[EV]** https://kenney.nl/assets/nature-kit . Recorte: rochas/clusters/penhascos simples. Peça a peça no zip = **[NV auditoria]**.
2. **KayKit Forest (tier FREE)** — FREE inclui rocks (“100+ models of trees, rocks, bushes, and grass”), CC0, atlas gradiente 1024² **[EV]** https://kaylousberg.itch.io/kaykit-forest . Penhasco modular completo é tier EXTRA pago na mesma página **[EV]** — fora sem decisão de compra. Tris = **[NV auditoria]**.
3. **Scitizia Nature 64** — a página lista rochas (rock, large rocks, snowy rock) no grupo de arbustos/grama/rochas e um portal de túnel em bloco de rocha com galeria (**tunnel portal**) nas peças de túnel/ferrovia **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; é a referência de forma mais próxima para a boca de caverna, mas o portal de túnel de concreto **não** é a caverna da Montanha — adaptar ou modelar original (item 9). Licença CC0 1.0 **[EV]** mesma URL; GitHub **[EV]** https://github.com/kayquer/scitizia-natureza-64 .
4. **Poly Pizza por modelo (lacunas):** licença por modelo na página **[EV]** https://poly.pizza/m/QN3Ru02ayU ; termos sem scraping **[EV]** https://poly.pizza/docs/tos . Modelo/página específicos de penhasco = **[NV]** até abrir.
5. **Original** em Blender para caverna e penhasco-canto se nenhum CC0 servir — estilo facetado único, depois decimar aos tetos B/C.
6. Greybox = cone atual; final = kit auditado/normalizado.

Pesquisa em EN+PT-BR+ES: Scitizia declara as três línguas na página **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; Kenney/KayKit são primárias EN.

## 6. Licença e proveniência

- CC0 arquivável: Kenney **[EV]** https://kenney.nl/assets/nature-kit ; KayKit FREE (não EXTRA/Source pagos sem decisão) **[EV]** https://kaylousberg.itch.io/kaykit-forest ; Scitizia CC0 1.0 **[EV]** https://kkyqr.itch.io/scitizia-nature-64 .
- Poly Pizza: badge por modelo na página do download **[EV]** https://poly.pizza/m/QN3Ru02ayU ; CC-BY só com crédito; BY-SA/NC/ND fora (síntese §0.4).
- Caverna/penhasco original: autoria do repo no manifesto. Por arquivo: `fonte_url, autor, data_aquisicao, sha256, bytes, tris medidos, licenca_spdx` (§11 da síntese). Snapshot da licença em `LICENSES/` datado de 2026-12-12 na aquisição real (não nesta pesquisa).

## 7. Acessibilidade e localização

- Rocha de quebra de caminho ≠ rocha decorativa por **forma/escala**, nunca só por cor — daltonismo não pode transformar marco em enfeite.
- Penhasco/caverna sem texto; a boca da caverna não pode ser o único sinal de “entrada” da ilha (redundância via HUD/mapa, briefings 200–218).
- Neblina da Montanha (083) + penhasco escuro: garantir que o platô jogável mantenha contraste contra a parede de pedra atrás dele.

## 8. QA — critérios de aceitação

- [ ] Tetos medidos no arquivo final: avulsas/clusters ≤400 tris; penhasco/caverna ≤2.500 tris.
- [ ] glTF-Validator limpo, sem extensões proibidas; pivô no chão.
- [ ] Montagem Montanha-teste: penhasco fecha o fundo, caverna lê como boca (escuro interno visível), rochas não tapam o centro do platô — captura em escala nativa.
- [ ] Nenhuma peça com brilho especular de “cristal”; mancha de minério fosca.
- [ ] Manifesto por arquivo com licença arquivada.

## 9. Riscos, alternativas e pendências [NV]

- **[NV auditoria]** se Kenney/KayKit FREE têm de fato penhasco alto/caverna utilizável — provável que a caverna nasça original; reservar orçamento para modelar 1 peça.
- **[NV]** portal de túnel do Scitizia (concreto de ferrovia) reutilizado como “caverna” pode ler errado (industrial × montanha natural) — só como referência de construção, não como asset final sem adaptação.
- Risco de escala: penhasco dimensionado antes do 080 fechar a altura da ilha exigirá reescala; preferir peças parametrizáveis por altura.
- Alternativa rejeitada: penhasco como parte do talude genérico (081) — a Montanha precisa de parede própria, distinta da margem de rio/areia.
