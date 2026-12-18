# 089 — Delta: mangue-vermelho (raízes-zanca), pneumatofóros, ninfeia e vegetação de brejo

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 089__delta-mangue-vegetacao-aquatica |
| Asset (pt-BR) | Mangue-vermelho com raízes-zanca, pneumatofóros, propágulos, ninfeia e capim-de-brejo do Delta-1 (Ilha do Mangue) |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 |
| Depende de (IDs) | 001 (direção de arte); plataforma/lama transversais (080–086 — lama/poças em código, não aqui) |
| Bloqueia (IDs) | 090 (palafita/trapiche sobre a margem), 091 (dique), 095 (dressing do Delta) |
| Impacto no jogador | identidade + legibilidade (Delta-1 é a entrada do comércio; coleta do Camponês acontece aqui) |
| Esforço estimado | L — modelagem original botânica + 3 variantes de copa; sem fonte CC0 utilizável (justificativa radical em §5) |
| Estado no repo hoje | ausente (cliente atual tem árvores/rochas genéricas procedurais, sem mangue — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Delta-1 (Ilha do Mangue, GDD §8.4): coleta de alimentos em posto neutro (Camponês, 3 Suprimentos/6 s), ponto de partida da rede comercial do Delta. O mangue-vermelho com **raízes-zanca arqueadas**, pneumatofóros emergindo da lama e a lâmina d'água sombreada são a assinatura visual da rota Inferior e o fundo contra o qual palafita (090), canoa (090) e dique (091) se leem. Sem este asset: árvores genéricas de floresta sobre água — o jogador não reconhece “Delta” nem onde é margem coletável vs. água profunda.

## 2. Direção (visual/sonora/de conteúdo)

Low-poly facetado, botânica estrutural primeiro: tronco curto, **raízes-zanca** em arco múltiplo (silhueta-assinatura, legível em contraluz), copa folhosa em 3 variantes de agrupamento de facetas, casca avermelhada→cinza, interior de raiz mais claro. Vegetação rasteira: pneumatofóros (estacas finas verticais saindo da lama), propágulos alongados pendentes, ninfeia (folhas flutuantes planas, flor opcional discreta sem brilho fantástico), capim-de-brejo (tufos altos finos).

- **LOCKS:** raízes-zanca visíveis em todas as variantes (nunca tronco reto em lama); escala métrica real (mangue 4–8 m); lâmina d'água em código (transversal), vegetação flutuante pousada sobre ela sem afundar.
- **EXCLUDES:** magia/brilho nas plantas, palmeira tropical genérica como substituto, árvore seca/pinheiro (isso é Superior, 080–086), texto/marca em troncos.

## 3. Entregáveis (lista fechada)

1. `mangue_vermelho_adulto_A.glb`; 2. `mangue_vermelho_adulto_B.glb`; 3. `mangue_vermelho_adulto_C.glb` — 3 adultos (mesma estrutura de raiz, copas A/B/C).
4. `mangue_jovem.glb` — indivíduo baixo (raízes-zanca em formação).
5. `cluster_raizes_zanca.glb` — conjunto de raízes-zanca sem copa (margem/detalhe).
6. `pneumatofóros_cluster.glb` — campo de pneumatofóros (estacas da lama, ao redor da base).
7. `propagulos_mangue.glb` — sementes alongadas (pendentes + caídas na lama, peças separadas).
8. `ninfeia_cluster.glb` — folhas flutuantes agrupadas (plano Y≈água, borda facetada).
9. `capim_brejo_tufo.glb` — tufo de capim-de-brejo (lâminas finas, base na lama).
10. `junco_taboa_margem.glb` — junco/taboa de margem do Delta (só variante Delta; conjunto Superior fica nos transversais).

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; Y-up, origem na base do tronco a y=0 (nível da lama); raízes abaixo do 0 só o enterrado mínimo | síntese §0.3/§1 [EV] |
| Teto Insurgência | A-Veg ≤800 tris/adulto; clusters/tufos ≤300 (F-Tile) | síntese §1 [EV] |
| Dimensões | adulto 4–8 m de altura total **[HIPÓTESE de modelagem]**; copa Ø3–6 m **[HIPÓTESE]** — GDD não fixa medidas de vegetação | GDD §8.4 (sem dimensão) **[NV canon]** |
| Materiais | cor chapada por parte (casca/raiz/folha/propágulo), sem textura fotográfica; ninfeia opaca | direção §2 (projeto) |
| Kenney Nature (checado, não cobre) | Nature Kit: 330 assets CC0, tags nature/tree/rock/foliage — nenhuma categoria de mangue/raiz-zanca declarada | **[EV enumeração da página]** https://kenney.nl/assets/nature-kit |
| Scitizia Nature (checado, não cobre) | 11 árvores enumeradas: pinheiro, folhosa, ipê, **palmeira**, bananeira, cacto, árvore seca… — sem mangue | **[EV enumeração]** https://kkyqr.itch.io/scitizia-nature-64 |
| kkyqr City (checado, não cobre) | Vegetação 7: araucária, arbusto, buriti (palmeira), ipê-amarelo…; Beira-rio 6 sem mangue | **[EV enumeração]** https://kkyqr.itch.io/low-poly-city-kit |
| Buscas EN/PT-BR/ES | “mangrove low poly CC0”, “mangue 3D low poly CC0”, “manglar baja poligonal CC0” — a busca web desta sessão foi limitada (HTTP 429) | **[NV busca exaustiva]** — ver §5 justificativa radical |

## 5. Caminho de produção

**Justificativa radical (original obrigatório):** nenhum pacote primário verificável cobre mangue-vermelho com raízes-zanca. Evidência por enumeração de catálogos, não por ausência de busca: Kenney Nature (330 assets, categorias declaradas nature/tree/rock/foliage) **[EV]** https://kenney.nl/assets/nature-kit; Scitizia Nature 64 (11 árvores listadas uma a uma, sem mangue) **[EV]** https://kkyqr.itch.io/scitizia-nature-64; kkyqr City Kit (vegetação 7 + beira-rio 6 enumerados, sem mangue) **[EV]** https://kkyqr.itch.io/low-poly-city-kit. A busca web ampla EN/PT-BR/ES ficou **[NV]** (rate limit 429 nesta sessão) — portanto a afirmação é “nenhum pack **verificável nas primárias consultadas**”, e qualquer achado futuro exige re-auditoria de licença/tris antes de trocar o plano. Usar palmeira/buriti genérico como “mangue” violaria a silhueta (§2).

1. Referência botânica: fotos de mangue-vermelho (raízes-zanca, pneumatofóros, propágulos) com licença arquivada no manifesto — coleta **[NV]** nesta sessão (nenhuma foto embarcada sem licença verificada, padrão síntese §8.2).
2. Modelar no Blender (low-poly facetado, raiz em arcos extrudados, copa em facetas agrupadas): adulto ×3 variantes, jovem, clusters. Alternativa determinística no espírito do kit-fonte: script Python p/ Blender 4.5 **[EV padrão kkyqr]** https://kkyqr.itch.io/low-poly-city-kit — decisão de autoria **[NV]**.
3. Instanciar em cena variando rotação/escala 0,8–1,3 (padrão de instanciação declarado p/ vegetação) **[EV]** https://kkyqr.itch.io/scitizia-nature-64; ninfeia/capim como F-Tile repetível.
4. Export GLB limpo; greybox provisório = cones/cilindros verdes do cliente atual até a entrega.
5. Lama/poças e lâmina d'água: **código/shader transversal** (síntese §1.1/§1.4) — não são entregáveis deste briefing, só o nível de apoio (y=0 lama, y=água) é contrato.

## 6. Licença e proveniência (ação obrigatória)

- Obra **original do projeto** (Blender/script), sem fonte CC0 porque nenhuma verificável cobre → registrar autoria e ferramenta no manifesto (síntese §11.1); nenhuma licença de terceiro a arquivar além das fotos de referência **se** forem usadas (aí: snapshot datado + URL + SPDX por foto; foto sem licença clara = não usar).
- Não importar malha de mangue de pacote não auditado: QAL/Mixamo/Unity-bruto estão fora (síntese §0.4). Kenney/kkyqr/Scitizia acima são citados só como evidência de ausência — **nada deles embarca neste briefing**.
- Hash SHA-256 por GLB + `tecnico{triangulos}` no manifesto antes da cópia ao repo.

## 7. Acessibilidade e localização

- Margem coletável legível por **estrutura** (raiz-zanca + lama) e não só por verde; em daltonismo, ninfeia/capim se distinguem por altura/forma, não por matiz.
- Sem informação só em cor: borda do brejo marcada também por mudança de elevação/estacas (090).
- pt-BR; glossar na 1ª ocorrência no material final: *pneumatofóros* = raízes respiratórias que emergem da lama; *propágulo* = semente alongada do mangue.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Adultos ≤800 tris; clusters/tufos ≤300 — contagem por arquivo no manifesto.
- [ ] Silhueta da raiz-zanca reconhecível a 25 m (alcance de ilha) em screenshot sem copa (teste de contraluz).
- [ ] Origem em y=0 na lama; ninfeia não afunda nem flutua acima da lâmina em código (teste em cena).
- [ ] Validator verde; nenhuma textura fotográfica embutida.
- [ ] Manifesto declara “original” + referência fotográfica licenciada ou “sem referência embarcada”.

## 9. Riscos, alternativas e pendências [NV]

- Busca exaustiva EN/PT-BR/ES por pack de mangue CC0 **[NV]** (429 nesta sessão): retomar antes de modelar; se aparecer CC0 verificável com raízes-zanca, este briefing volta a §5 para decisão.
- Contagem de tris da copa pode estourar A-Veg 800 com 3 variantes → simplificar faceta, não a raiz (estrutura é o LOCK).
- Desempenho: Delta tem repetição alta → instanciar e testar draw calls; LOD/impostor só P2 (síntese §2.1 análogo).
- Medidas 4–8 m são **[HIPÓTESE]** de modelagem, não canon do GDD.
