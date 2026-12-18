# 086 — Acessórios da Rota Superior

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1.2 (mirante do Vale, cata-vento,
> cerca+porteira, pilha de troncos/carvão — P0/P1/P2), GDD §8.2 (Floresta/Montanha/Vale), §13;
> cliente atual sem acessórios. **[EV]** com URL; **[NV]** não verificado; tris em zip = **[NV auditoria]**.
> **Fora deste briefing (só cross-ref):** aqueduto completo e alavancas ×3 — briefings 042 e 102–105.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 086__acessorios-rota-superior |
| Asset (pt-BR) | Acessórios ambientes da Rota Superior: mirante do Vale, cata-vento, cerca+porteira, pilhas de troncos/carvão, trilha de terra |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P1 (porteira/cerca e pilhas) — mirante P0 dentro do Vale; cata-vento P2 |
| Depende de | 080 (platô), 081 (talude/margem), 084 (vegetação), 085 (rocha) |
| Bloqueia | — (fecha o pacote Superior; 095 fornece as peças genéricas irmãs) |
| Impacto no jogador | identidade/legibilidade: acessórios contam “quem viveu/trabalhou aqui” e orientam rotas (trilha, porteira, mirante) |
| Esforço estimado | M — maioria reaproveita kits CC0 auditados nos briefings irmãos; mirante e cata-vento são peças originais simples |
| Estado no repo hoje | ausente — nenhum acessório; só árvores-cone e rochas-cone procedurais por ilha |

## 1. Objetivo e papel no jogo

A Rota Superior (GDD §8.2) é a cadeia solo da Autossuficiência: Floresta (aqueduto — 042/102–105), Montanha (alavancas ×3 — 042/102–105), Vale `[HIPÓTESE]` (passagem estreita, vento, sobrevivência de 45 s coletando 2 peças). Os acessórios deste briefing são o **mobiliário de leitura** dessas três ilhas: a porteira e a cerca que dizem “entrada permitida/vedada”, a trilha de terra que costura o caminho de coleta, o mirante no ponto alto do Vale, o cata-vento que marca vento (Vale) e as pilhas de troncos/carvão que ligam a Floresta/Montanha ao trabalho.

Nenhum acessório é interativo aqui: porteira não abre por comando, cata-vento não gira por sistema da simulação (rotação de apresentação do cliente OK). Aqueduto e alavancas são explicitamente de outros briefings.

Sem este asset, as ilhas Superior são platô+vegetação+rocha nus; a leitura “lugar habitado/trabalhado” fica para o *dressing* genérico do 095.

## 2. Direção

- **Silhueta (LOCK):** madeira rústica facetada, estruturas baixas e largas; mirante = plataforma de tábuas sobre troncos com guarda simples; cata-vento = torre fina com pás de paleta (não moinho holandês de cartão-postal).
- **Paleta (LOCK):** terracota/madeira envelhecida + cinza-pedra sobre o verde-água da Floresta (GDD §13.3 `[HIPÓTESE]`), dessaturada; carvão = preto fosco; nada de tinta viva de “parquinho”.
- **EXCLUDES:** sem marca real, sem texto/placa com nome de lugar nestas peças (sinalização é UI/marcadores), sem estética de chalé alpino ou faroeste — o Vale é passagem de trabalho, não cenário turístico. Sem aqueduto, sem alavancas (cross-ref).

## 3. Entregáveis (lista fechada)

1. `superior/mirante_plataforma.glb` — plataforma de observação do Vale: piso de tábuas, 4 apoios, guarda de varas; sem telhado.
2. `superior/cata_vento.glb` — cata-vento de fazenda: torre treliçada curta + rotor de paletas como nó separado nomeado `rotor` (giro de apresentação pelo cliente; animação final **[NV]**); pás como mesh própria pronta para girar.
3. `superior/cerca_reta.glb` — trecho de cerca de estacas (módulo repetível, casa com o kit genérico do 095 sem duplicar nome).
4. `superior/porteira.glb` — porteira de tábuas com dobradiça, estado fechado apenas (abrir/fechar é **[NV]** sistema futuro; malha única).
5. `superior/pilha_troncos.glb` — pilha de troncos cortados (lenha/torras empilhadas).
6. `superior/pilha_carvao.glb` — monte de carvão sobre lona/terra (saco aberto ao lado é do 095).
7. `superior/trilha_terra` — faixa de trilha: tile de terra batida do 081 + pedras-guia do 085 assentadas em linha; a faixa fina/detalhe de textura é dos briefings 170–177, aqui fica a geometria da faixa (plano elevado 1–2 cm conceitual, valor **[NV]**).
8. `superior/mirante_escada.glb` — escada rústica de acesso ao mirante (peça separada, encosta no item 1).

Nomes internos nos zips-fonte = **[NV auditoria]**; o recorte acima é a meta, não o índice dos pacotes.

## 4. Especificações técnicas

- **Arquétipos da síntese:** `C-Mod` ≤2.500 tris (mirante, cata-vento, cerca/porteira, escada); `B-Rocha` ≤400 para pilhas simples (reclassificar a C se a pilha passar de 400 **[NV]** contagem); trilha = `F-Tile` ≤300/tile 2×2 m via tile do 081.
- **Formato Bevy 0.20.1:** GLB Y-up, origem no chão, metros; sem Draco/meshopt/quantização/extensões de textura glTF **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin **[NV]**). Rotor do cata-vento como nó nomeado (`rotor`) para o cliente girar sem eixo calculado por bounding box.
- **Estados:** porteira só fechada; pilhas sem estado dinâmico; mirante sem dano/destruição (não é estrutura de gameplay).
- **Textura:** flat/vertex color primeiro; textura de tábua/carvão é 170–177. Teto ≤2048² (GDD §14.1) se houver.

## 5. Caminho de produção

1. **Scitizia Nature 64 (kkyqr)** — a página lista, no grupo “farm and roadside”, *open farm gate*, celeiros, silos e um *farm windmill* cujas pás são “separate mesh, ready to spin” **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; licença CC0 1.0, GLB metros/Y-up **[EV]** mesma URL; GitHub **[EV]** https://github.com/kayquer/scitizia-natureza-64 . É a fonte primária mais próxima de porteira/cata-vento — mas o windmill de fazenda deles **não** vira automaticamente o cata-vento do Vale: adaptar silhueta ou modelar original. Arquivos do zip = **[NV auditoria]** peça a peça.
2. **Kenney Nature Kit** — “CC0 License, 330 assets” **[EV]** https://kenney.nl/assets/nature-kit ; recorte: cercas, troncos, tábuas. Nomes/tris no zip = **[NV auditoria]**.
3. **KayKit Forest FREE** — CC0, rocks/bushes/grass/trees (troncos mortos caem no 084) **[EV]** https://kaylousberg.itch.io/kaykit-forest ; cercas/mirante provavelmente **não** estão no FREE (terreno modular é EXTRA pago **[EV]** mesma página) — não prometer peça do EXTRA sem compra registrada.
4. **Original** (provável): mirante+escada e cata-vento do Vale em Blender facetado simples, se a curadoria CC0 não atingir a silhueta de trabalho (não-turística) exigida no §2.
5. **Poly Pizza por modelo:** só lacuna com badge legível na página **[EV]** https://poly.pizza/m/QN3Ru02ayU ; termos sem scraping **[EV]** https://poly.pizza/docs/tos .
6. Greybox = nenhum (ausente hoje); provisório aceitável = caixas/cercas do 095 até este kit fechar.

Pesquisa EN+PT-BR+ES: Scitizia declara EN/PT/ES na página **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; demais primárias EN.

## 6. Licença e proveniência

- Scitizia CC0 1.0 **[EV]** https://kkyqr.itch.io/scitizia-nature-64 (arquivar `LICENSE`/`catalogo.json` do download); Kenney CC0 **[EV]** https://kenney.nl/assets/nature-kit ; KayKit **somente FREE** CC0 **[EV]** https://kaylousberg.itch.io/kaykit-forest — EXTRA/Source são pagos e ficam fora salvo decisão registrada.
- Originais: autoria do repo. Poly Pizza: badge por modelo **[EV]**; BY com crédito, BY-SA/NC/ND fora.
- Manifesto por arquivo (§11 da síntese) com `fonte_url/autor/data/sha256/bytes/tris`. Cross-ref registrado no manifesto: aqueduto/alavancas fora (042/102–105).

## 7. Acessibilidade e localização

- Porteira/trilha/mirante orientam por **forma e posição**, nunca só por cor; trilha de terra clara sobre platô verde escuro mantém leitura para daltonismo.
- Cata-vento girando (apresentação) precisa de modo “reduzir movimento” **[NV]** de opção do cliente; no mínimo, rotor lento dessincronizado do vento real não deve simular evento de gameplay.
- Sem texto nas peças; nomes de ilha/rotas vivem em HUD/mapa. Termos de pacote em EN são glossados no manifesto/catálogo, não em tela.

## 8. QA — critérios de aceitação

- [ ] Tetos por arquétipo medidos no GLB final (C ≤2.500; pilhas conferidas contra B/C).
- [ ] glTF-Validator limpo; nó `rotor` presente e girável em cena de teste (se o cata-vento for de terceiros sem nó separado, reexportar com o nó **[NV]** custo).
- [ ] Montagem Vale-teste: mirante+escada assentados sem flutuar, trilha contínua platô→porteira→mirante, pilhas encostadas coerentes — captura em escala nativa.
- [ ] Nenhuma peça lê como turística/marca real; paleta dentro da família terracota/cinza dessaturada.
- [ ] Manifesto completo; nenhuma peça de tier pago sem registro de compra/licença.

## 9. Riscos, alternativas e pendências [NV]

- **[NV auditoria]** se KayKit FREE/Scitizia têm cerca/porteira nas silhuetas necessárias e com tris dentro do teto — provável modelagem original de mirante/cata-vento; aceitar esse custo em vez de forçar peça errada.
- **[NV]** animação do rotor na Bevy 0.20.1 (sistema de apresentação) — *fallback* é rotor estático em ângulos variados por cópia; não bloquear o kit por causa do giro.
- Sobreposição com o 095 (cercas genéricas): este briefing entrega o **arranjo Superior** (porteira do Vale, cerca que fecha a passagem); o 095 entrega peças genéricas reutilizáveis. Se a auditoria mostrar duplicação, fundir no 095 e deixar aqui só o arranjo — decisão no spike de curadoria.
- Pilha de carvão pode colidir visualmente com ponto de coleta (040–051): carvão deste asset é monte decorativo fosco, sem ícone de recurso — diferenciar por forma/contexto.
