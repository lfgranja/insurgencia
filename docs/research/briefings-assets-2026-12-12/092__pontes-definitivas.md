# 092 — Pontes definitivas: madeira, concreto e pedra em arco

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 092__pontes-definitivas |
| Asset (pt-BR) | Pontes definitivas de madeira, de concreto e de pedra em arco (Travessia permanente entre ilhas do Delta e ligações) |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P1 (madeira/concreto) / P2 (pedra em arco) |
| Depende de (IDs) | 090 (margem/trapiche — encontros), 091 (canal/muro quando aplicável) |
| Bloqueia (IDs) | 095 (dressing); rotas permanentes do mapa (GDD §8.1) |
| Impacto no jogador | legibilidade de gameplay (rota permanente vs. atalho temporário) + identidade |
| Esforço estimado | M — peças CC0 declaradas; o trabalho é seleção, escala e o “piso” que a fonte omite |
| Estado no repo hoje | ausente no cliente (só a *ponte provisória* construível existe como conceito no sim protótipo — síntese §3.1, outro briefing) |

## 1. Objetivo e papel no jogo

Ligações **permanentes** entre ilhas/margens do arquipélago (mapa GDD §8.1), em contraste com a **Ponte Provisória construível** do Artesão em Delta-3 (60 PV, 45 s, atalho de 8 s — GDD §8.4), que é outro asset (props, síntese §3.1) e **não** está aqui. As definitivas são cenário permanente: madeira (20 m) nas travessias rústicas do Delta, concreto (28 m) nas ligações urbanas/industriais, pedra em arco nos vãos estreitos/riachos. Sem elas, toda travessia parece temporária/construível e o jogador não lê a infraestrutura herdada do Estado.

> **Fora de escopo:** ponte provisória construível (esqueleto→tábuas por terços→oscilação) — briefing de props P0 (síntese §3.1), não este. Aqui nenhuma peça é construível/destrutível por regra; estado único intacto.

## 2. Direção (visual/sonora/de conteúdo)

Três materiais, três silhuetas inconfundíveis: **madeira** (vigas+guarda-corpo de tábua, pilares de madeira), **concreto** (tabuleiro+viga retangular, pilares maciços), **pedra em arco** (arco de aduelas, encontros de alvenaria). Cor chapada, sem faixa de time (infraestrutura neutra/herdada), sem texto em placa.

- **LOCKS:** vão e largura declarados por peça (§4) constantes entre variantes; guarda-corpo legível (não é ponte de rodovia); encontros (abutments) incluídos ou declarados ausentes.
- **EXCLUDES:** ponte provisória de tábuas soltas (outro ID), ponte pênsil/esculpida decorativa como padrão, faixa de equipe, veículo sobre a ponte (só cenário/colisão de passagem).

## 3. Entregáveis (lista fechada)

1. `ponte_madeira_20m.glb` — ponte de madeira 20 m (vigas, guarda-corpo, pilares, encontros; piso conforme §5.3).
2. `ponte_concreto_28m.glb` — ponte de concreto 28 m (tabuleiro, viga, pilares).
3. `ponte_pedra_arco_vao_estreito.glb` — ponte de pedra em arco p/ valas/riachos estreitos.
4. `ponte_concreto_tile_2x2.glb` — alternativa modular curta (tile 2×2 que substitui tile de água) p/ ligações de grade urbana.
5. `ponte_madeira_tile_2x2.glb` — alternativa modular curta de madeira (tile 2×2).
6. `encontro_ponte_kit.glb` — encontros/rampas de acesso avulsos (complemento quando a fonte omitir).

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; metros, Y-up, origem no eixo/centro no chão (fonte); normalizar frente | **[EV]** https://kkyqr.itch.io/scitizia-nature-64 |
| Ponte madeira na fonte | **20 m**, com convés, guarda-corpos, pilares e encontros — mas a página também declara genericamente “bridges come without the road deck” | **[EV detalhes]** vs **[EV declaração geral mesma URL]** → contradição a resolver no download **[NV]** |
| Ponte concreto na fonte | **28 m** de concreto | **[EV mesma URL]** |
| Ponte pedra na fonte | arco de pedra p/ valas/riachos estreitos (**sem vão declarado**) | **[EV mesma URL]**; vão **[NV]** |
| Tiles alternativos | Cidade kkyqr: ponte de concreto e ponte de madeira como tiles 2×2 que “substituem um tile de água” (21 peças de rua) | **[EV]** https://kkyqr.itch.io/low-poly-city-kit |
| Tetos declarados (fontes) | Scitizia: 12–4.650 tris/arquivo, 3,1–608,1 KB, zip modelos 832 kB. Cidade: ≤1.500 tris, ≤150 KB/modelo | **[EV URLs acima]** |
| Tris do arquivo exato de cada ponte | em `catalogo.json` das fontes — **[NV até download]**; teto Insurgência C ≤2.500 / hero ≤4.000 | síntese §1 [EV] |
| Kenney (reserva, síntese §1.4) | pontes definitivas CC0 via segmentos Kenney Nature / pontes kkyqr — Nature Kit 330 assets CC0, conteúdo de ponte **[NV por modelo]** | **[EV kit]** https://kenney.nl/assets/nature-kit; item **[NV]** |

## 5. Caminho de produção

1. **Scitizia Nature 64 (CC0)** **[EV]** https://kkyqr.itch.io/scitizia-nature-64: selecionar as 3 pontes (madeira 20 m, concreto 28 m, pedra arco) + ler `catalogo.json`.
2. **kkyqr City Kit (CC0)** **[EV]** https://kkyqr.itch.io/low-poly-city-kit: tiles-ponte 2×2 (concreto/madeira) como peças curtas de grade.
3. Resolver a contradição do piso: abrir o GLB da ponte de madeira e confirmar se o convés existe **[NV até download]**; se faltar, modelar só o piso (tábuas/concreto fino) no Blender mantendo o resto — registrar como edição no manifesto.
4. Normalizar escala p/ metros (fontes já declaradas em metros na Scitizia **[EV]**; Cidade em unidades de lote → converter), frente única, Validator/allowlist.
5. Greybox = vão com tábua procedural (não confundir com a provisória construível do sim).

## 6. Licença e proveniência (ação obrigatória)

- Scitizia + City Kit: CC0 1.0, comercial liberado, crédito opcional **[EV §4]**; AI disclosure do kkyqr **[EV]** — decisão editorial **[NV]**.
- Piso modelado (§5.3, se preciso): autoria do projeto, edição registrada (hash de origem ≠ hash final).
- Snapshot CC0 + manifesto por arquivo (síntese §11.1/§11.2). Kenney Nature, se usado: CC0 sem atribuição exigida **[EV]** https://kenney.nl/support.

## 7. Acessibilidade e localização

- Material da ponte legível **por silhueta** (arco de pedra vs. viga de concreto vs. tábua/guarda-corpo de madeira) — daltonismo não confunde as travessias.
- Guarda-corpo contínuo como sinal de “passagem permitida”; ausência de cor de equipe (infraestrutura neutra) evita leitura de território.
- Escala 200%: juntas de tábua/aduelas não viram ruído. Sem texto em placa de ponte.
- pt-BR; glossar *encontro* (apoio de alvenaria nas extremidades da ponte) na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Vão conferido em cena: madeira 20 m e concreto 28 m assentam encontro a encontro sem flutuar sobre a água.
- [ ] Piso/convés presente e contínuo (resolve a contradição §4 com evidência do arquivo).
- [ ] Tris/bytes por arquivo dentro dos tetos e somados ao orçamento de mapas (síntese §11.3).
- [ ] Validator verde; colisão de passagem (tabuleiro) separada da malha visual declarada.
- [ ] Nenhuma peça marc/estado como “provisória construível” — conferência por manifesto.

## 9. Riscos, alternativas e pendências [NV]

- Contradição interna da página Scitizia sobre o piso das pontes **[NV até download]** — é o risco nº 1 deste briefing.
- Vão da ponte de pedra não declarado **[NV]**; se não servir ao canal, entra como peça curta de vala, não como travessia de ilha.
- Kenney Nature como reserva: segmento de ponte específico **[NV]** até download/auditoria.
- Largura de tabuleiro das fontes é de estrada de rali/cidade — conferir contra avatar+escolta do Delta-5 [HIPÓTESE de uso] em cena.
