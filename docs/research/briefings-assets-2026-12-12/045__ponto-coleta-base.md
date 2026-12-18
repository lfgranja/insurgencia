# 045 — Ponto de Coleta (base)

| Campo | Valor |
|---|---|
| ID / arquivo | 045__ponto-coleta-base |
| Asset (pt-BR) | Base neutra do ponto de coleta (totem + plataforma), compartilhada pelas variantes de recurso |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 046, 047, 048 |
| Impacto no jogador | legibilidade de gameplay (estoque/recarga do ponto lidos pela altura da pilha) |
| Esforço estimado | M — base × variantes de pilha (cheio/minguando/esgotado) + variante destruído proposta |
| Estado no repo hoje | existe procedural (cilindro amarelo no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Estrutura neutra de coleta de recurso (síntese §3.5: totem 1,6 m + 3 caixotes,
estoque lido por altura da pilha) [EV local]. Variantes por recurso são 046
(Materiais), 047 (Suprimentos), 048 (Ouro) — esta base é o esqueleto comum.
**Reconciliação GDD×sim (explícita, vale p/ 045–048):**

| Grandeza | GDD §9.3 | Sim `origin/dev` [EV local] |
|---|---|---|
| Pontos no mapa | 18 `[HIPÓTESE]` (6 Superior + 10 Delta + 2 Central) | 1 no espelho local (`POSICAO_PONTO_COLETA=(-4,4)`) |
| Rendimento | 3 un / 6 s com aliado a ≤4 m; 2 aliados não duplicam | 5 Materiais / ciclo de 90 ticks (3 s), coletor único contínuo |
| Estoque | contínuo enquanto presente (sem ciclos) | `CICLOS_ESTOQUE_PONTO=3` ciclos (=15 un) e esgota |
| Recarga | 60 s se destruído (30 PV) | 600 ticks (20 s) após esgotar; sem PV/campo de dano |
| Alcance | 4 m | `ALCANCE_PONTO_COLETA_M=1.0` |
| Recurso | por ponto (Mat/Supr…) | sempre Materiais (`MATERIAIS_POR_CICLO_PONTO=5`) |

Decisão de arte: modelar a base neutra e pilhas por **ciclos restantes (3/2/1/0)** —
o que o sim emite hoje — e tratar "destruído por PV" como variante **[proposta,
NV sim]** (não há `pv` em `PontoDeColeta{id,posicao,ciclos_restantes,recarga_ticks,
ciclo_ticks,coletor}`). Se o GDD prevalecer um dia, trocam-se as pilhas, não a base.
Nota: existe ainda `coletar_materiais` genérico (180 ticks) — mecanismo distinto
do ponto; não confundir as malhas [EV local].

## 2. Direção (visual/sonora/de conteúdo)

Posto de campo improvisado e neutro (sem dono): plataforma de tábuas, totem de
madeira com entalhe de recurso (a variante entra aqui), cobertura mínima ou toldo
simples conforme a ilha (ambiente). Paleta por rota via materiais (misturar
GDD §13.3) sem pintar a base de facção. **LOCKS:** footprint, altura do totem e
`socket_pilha` idênticos nas 3 variantes; cor de facção proibida (ponto neutro).
**EXCLUDES:** logo/marca, texto, baú de tesouro pirata na base (Ouro é 048),
magia/brilho de "recurso", estereótipo de pobreza como decoração (GDD §13.5).

## 3. Entregáveis (lista fechada)

Malhas separadas (sem morph), pilha trocada por `ciclos_restantes`:

- `ponto_coleta_base.glb` — plataforma + totem + toldo mínimo + `socket_pilha` (comum)
- `ponto_coleta_pilha_3.glb` — pilha cheia (3 ciclos) — conteúdo vem da variante (046/047/048)
- `ponto_coleta_pilha_2.glb` — pilha 2/3
- `ponto_coleta_pilha_1.glb` — pilha 1/3
- `ponto_coleta_pilha_0.glb` — plataforma vazia/esgotada (recarga)
- `ponto_coleta_destruido.glb` — destroços **[proposta, NV sim]** (só se PV entrar no sim)
- anel de solo de interação Ø2 m (disco fino) **[proposta]** marcando o alcance — ver §9 p/ divergência 1 m × 4 m
- espelho procedural greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, metros, origem no centro da plataforma; sem Draco/meshopt/quantização/textura-basisu [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Totem 1,6 m [EV local síntese §3.5]; plataforma 2×2 m **[proposta]**.
- Pivôs/sockets: `pivo_base`, `socket_pilha`, `socket_icone` (entalhe da variante), `pivo_toldo`.
- Tris ≤ 500 (base) / ≤ 300 (pilha); sem textura no MVP; PNG futuro ≤ 2048² [EV local].
- **Estados ↔ sim:** `ciclos_restantes` 3→0 mapeia pilha_3…pilha_0; `recarga_ticks>0` = esgotado (20 s) [EV local]. Ciclo em curso (`ciclo_ticks`/90) pode baixar a pilha em degraus — **[proposta]** só ao completar ciclo (evita tremida) [NV sim].
- Opaco default; toldo de pano com `double_sided` de material se necessário [NV render] — campo `double_sided` existe em `StandardMaterial` [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html).

## 5. Caminho de produção

1. **Original procedural (preferido):** plataforma/totem em Blender ou primitivas; pilhas por subtração de peças (mesma peça ×N). GLB limpo [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referências CC0: OGA "Low Poly Crates And Barrels" (CC0; inclui versões *breakable* p/ destruído) [EV](https://opengameart.org/content/low-poly-crates-and-barrels); OGA "Cc0 crates + wooden pallet" (CC0; página declara 100–200 polígonos/caixote [EV página]) [EV](https://opengameart.org/content/cc0-crates-wooden-pallet); Kenney City Kit (Commercial) CC0 p/ mobiliário [EV](https://kenney.nl/assets/city-kit-commercial). Fetch OGA = 403 [EV]; downloads/internos **[NV]**.
3. Buscas PT-BR/DE ("caixotes/barris CC0") convergiram p/ OGA EN [EV 12/12/2026]; cobertura PT/DE **[NV]**.
4. Greybox: cilindro atual substituído por caixa+totem procedural já legível por altura.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0 aproveitado: snapshot datado + hash antes da cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Contagem de polígonos de terceiros só como alegação de página [EV]; medição própria **[NV]** até auditoria do download.

## 7. Acessibilidade e localização

- Estoque por **altura da pilha** (forma), redundante com HUD numérica; nunca só cor.
- Ícone do recurso por forma entalhada (046–048) — daltonismo-safe.
- Anel de solo é forma geométrica (disco), não cor-só — mas ver pendência de raio §9.
- Sem texto no material; pt-BR em docs/manifesto.

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris nos tetos; `socket_pilha` coincide ±0,01 m nas 3 variantes 046–048.
- [ ] Cliente `--minimizado`: 3 ciclos completos (5 Materiais/ciclo [EV local]) baixam a pilha 3→0; recarga de 600 ticks mostra pilha_0; novo ciclo reergue.
- [ ] Altura da pilha distinguível em captura P&B a 8 m (teste daltonismo/legibilidade).
- [ ] Manifesto/hash/licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim/GDD]** Raio de anel: sim 1 m × GDD 4 m — o disco entregue é **proposta**; desenhar o anel do sim (1 m) e tratar 4 m como pendência de design, ou anel por material transparente configurável **[NV]**.
- **[NV sim]** `destruido` sem PV no sim: entregar a malha marcada como proposta; não ligar a estado inexistente.
- Risco: 18 pontos do GDD com pilhas animadas = custo de overdraw — pilhas são malhas trocadas, sem animação contínua [NV perfil].
- Alternativa: se a economia mudar p/ renda passiva (GDD Delta-1), a base serve igual; muda só a pilha.
