# 048 — Ponto de Coleta: Ouro

| Campo | Valor |
|---|---|
| ID / arquivo | 048__ponto-coleta-ouro |
| Asset (pt-BR) | Variante Ouro do ponto de coleta (baú e moedas com entalhe) — especulativa |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P1 |
| Depende de (IDs) | 045 |
| Bloqueia (IDs) | — (nenhum sistema atual emite ponto de Ouro) |
| Impacto no jogador | identidade/legibilidade se a economia adotar ponto de Ouro (hoje: nenhuma) |
| Esforço estimado | S — baú + pilha de moedas reenquadrados sobre a base do 045 |
| Estado no repo hoje | ausente (e sem respaldo no sim — ver §1) |

## 1. Objetivo e papel no jogo

Variante **Ouro** da síntese §3.5 (baú+moedas, P1 [EV local]) sobre a base do 045.
**Reconciliação GDD×sim (crítica):** no GDD §9.3, Ouro vem de abate de jogador/Súdito
(+12) e interceptação (+2) — **não** de pontos de coleta neutros; os pontos rendem
Materiais/Suprimentos (§9.3) [EV local]. No sim de `origin/dev`, `PontoDeColeta`
credita só Materiais (5/ciclo de 90 ticks, 3 ciclos, recarga 600, alcance 1 m)
[EV local] — não há tipo Ouro em nenhum campo. Portanto este asset **não tem
sistema atual**: existe para (a) fechar o trio visual da síntese se a economia um
dia criar ponto de Ouro, e (b) explicitar que desenhar baú de tesouro como fonte
de renda contradiz o GDD (Ouro = circulação/negociação, não mina) **[NV decisão]**
. Se a decisão for "sem ponto de Ouro", este briefing é arquivado como
especulativo — o asset não deve entrar no slice.

## 2. Direção (visual/sonora/de conteúdo)

Baú de madeira com ferragens gastas, entreaberto, com pilha de moedas opacas
(discos baixos) — **sem brilho mágico**: metal quente só sob sol, nunca emissivo
de tesouro (síntese §4) [EV local]. Paleta: madeira escura + latão fosco.
Entalhe de moeda no totem. **LOCKS:** base/sockets do 045; baú fechado na pilha_0.
**EXCLUDES:** tesouro pirata/fantasia (Pilar II; GDD §13.1 recusa estética
épica), brilho/jingle visual, texto, marca real, "mina de ouro" como fonte natural.

## 3. Entregáveis (lista fechada)

- `ponto_ouro_bau.glb` — baú com tampa articulada no `pivo_tampa` (abre por altura de pilha)
- `ponto_ouro_pilha_3.glb` — baú aberto + moedas cheias
- `ponto_ouro_pilha_2.glb` — moedas a meio
- `ponto_ouro_pilha_1.glb` — poucas moedas
- `ponto_ouro_pilha_0.glb` — baú fechado vazio (sobre a base do 045)
- `ponto_ouro_entalhe.glb` — placa-entalhe de moeda p/ `socket_icone`
- espelho procedural (caixa + discos) greybox §13.2 — só se a variante for aprovada

## 4. Especificações técnicas

- GLB Y-up, origem na plataforma (045); sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Tris ≤ 400 (baú+moedas instanciáveis); metal `metallic` moderado sem textura no MVP [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html); PNG futuro ≤ 2048² [EV local].
- Pivôs: `pivo_tampa` (rotação 0–70° **[proposta]** = altura da pilha), sockets do 045.
- **Mapeamento [NV sim]:** nenhum — `ciclos_restantes`/tipo Ouro não existem. Se existirem, pilha_n segue o padrão de 046/047.
- Opaco (sem Blend) [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).

## 5. Caminho de produção

1. **Original procedural (preferido, se aprovada):** baú em Blender/primitivas, moedas como discos; GLB limpo. Não modelar antes da decisão de economia (§9).
2. Referências CC0 (forma apenas): OGA "Crates Chests Coins and Barrels Collection" (CC0; baús/moedas/caixotes) [EV](https://opengameart.org/content/crates-chests-coins-and-barrels-collection); OGA "Bag of coins" (CC0; bolsa com moedas) [EV](https://opengameart.org/content/bag-of-coins). Fetch OGA = 403 [EV]; downloads/internos **[NV]**.
3. Buscas PT ("baú moedas ouro CC0")/DE ("Truhe Münzen Gold CC0") ao vivo → mesmas primárias EN [EV 12/12/2026]; cobertura PT/DE **[NV]**.
4. Greybox: só em asset-view; não colocar no mapa sem sistema.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0: snapshot datado + hash antes de qualquer cópia (§11.2) [EV local].
- Tema "pirata/medieval" das páginas de referência é referência de geometria, **nunca** identidade final (EXCLUDES em §2).

## 7. Acessibilidade e localização

- Tampa do baú (ângulo) + entalhe de moeda = forma, não só cor metálica; daltonismo-safe.
- Sem texto; moedas sem inscrição legível **[proposta]** (evita glifo falso).
- Escala 200%: entalhe ≥15 cm **[proposta]** [NV teste].
- pt-BR no manifesto; "Ouro (moeda de troca)" já é termo do GDD §9.3.

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris ≤ 400; `pivo_tampa` 0–70° sem interpenetração; sockets vs. 045.
- [ ] Asset-view: pilhas 3→0 legíveis; baú fechado ≠ aberto à distância.
- [ ] Captura sem emissivo/brilho (regra síntese §4) [EV local].
- [ ] Decisão de economia registrada (§9) antes de qualquer integração — gate manual.

## 9. Riscos, alternativas e pendências [NV]

- **[NV decisão]** Ponto de Ouro não existe em GDD §9.3 nem no sim `PontoDeColeta` [EV local] — maior risco é produzir asset sem sistema e induzir leitura errada ("mina de ouro grátis").
- **[NV sim]** Se criado, precisa de tipo no ponto + rendimento (GDD não dá taxa p/ ponto de Ouro).
- Alternativa recomendada: arquivar este briefing como especulativo e reutilizar baú/moedas só como prop de negociação/aliança mercantil (ambiente), não como ponto.
- Dependência: só produzir após decisão explícita; bloquear 048 não bloqueia nada.
