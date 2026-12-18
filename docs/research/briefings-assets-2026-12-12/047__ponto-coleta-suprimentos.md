# 047 — Ponto de Coleta: Suprimentos

| Campo | Valor |
|---|---|
| ID / arquivo | 047__ponto-coleta-suprimentos |
| Asset (pt-BR) | Variante Suprimentos do ponto de coleta (sacos e fardos com entalhe) |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 045 |
| Bloqueia (IDs) | 089 (Delta-1/Mangue) |
| Impacto no jogador | legibilidade de gameplay (Suprimentos ≠ Materiais à distância, sem HUD) |
| Esforço estimado | S — sacos/fardos reutilizáveis em 4 alturas de pilha + entalhe |
| Estado no repo hoje | ausente (o ponto único do sim credita só Materiais) |

## 1. Objetivo e papel no jogo

Variante **Suprimentos** (síntese §3.5, P0 [EV local]): sacos e fardos com ícone
entalhado. No GDD, Suprimentos fluem do Delta-1 (Mangue): "3 Suprimentos a cada
6 s (renda passiva)" do Camponês em posto neutro (§8.4:405), e a tabela de
recursos (§9.3) dá +3/pulso por ponto, uso em milícia camponesa (20) e caravana.
**Reconciliação GDD×sim (obrigatória):** o sim de `origin/dev` **não tem ponto de
Suprimentos** — `PontoDeColeta` credita sempre Materiais (5/ciclo de 90 ticks,
3 ciclos, recarga 600, alcance 1 m) [EV local]; e o mecanismo do GDD em Delta-1 é
*renda passiva* (sem canalização), diferente do ciclo com coletor do sim.
Existe ainda `coletar_materiais` genérico (180 ticks → Suprimentos/Materiais na
síntese do agente [EV local AGENTS]) — não confundir com o ponto.
Logo: este asset é **visual-ready p/ um tipo que o sim ainda não emite** —
entrega-se a pilha por ciclos por paralelismo com 046 (mesma base do 045), mas o
vínculo estado↔recurso é **[NV sim]** até decisão de economia.

## 2. Direção (visual/sonora/de conteúdo)

Pilha de sacos de pano (esferas achatadas com boca amarrada) + fardos retangulares
amarrotados com corda, sobre a plataforma do 045. Paleta: lona bege/oliva gasto,
sem cor de facção. Entalhe de saco no totem. **LOCKS:** base/sockets do 045;
altura da pilha = estoque; boca do saco sempre voltada p/ fora (leitura de
"conteúdo mole" vs. tábuas rígidas do 046). **EXCLUDES:** sacos com logo/marca,
texto/rótulo legível, tema de esmola/pobreza decorativa (GDD §13.5: precariedade
como condição a transformar, nunca cenário), brilho.

## 3. Entregáveis (lista fechada)

- `ponto_suprimentos_pilha_3.glb` — 3 camadas de sacos/fardos
- `ponto_suprimentos_pilha_2.glb` — 2 camadas
- `ponto_suprimentos_pilha_1.glb` — 1 camada
- `ponto_suprimentos_pilha_0.glb` — vazio
- `ponto_suprimentos_saco.glb` — peça-saco reutilizável (montagem das pilhas)
- `ponto_suprimentos_entalhe.glb` — placa-entalhe de saco p/ `socket_icone`
- espelho procedural (esferas achatadas) greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, origem na plataforma (045); sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Tris ≤ 350/pilha (sacos como esferas de baixa subdivisão); sem textura no MVP; PNG futuro ≤ 2048² [EV local].
- Sockets herdados do 045: `socket_pilha`, `socket_icone`; pivô do saco `pivo_saco` (boca).
- **Mapeamento [NV sim]:** pilha_n por `ciclos_restantes` quando o tipo existir; hoje, demonstrável só por override de cliente/asset view. Renda passiva (GDD) não tem campo no sim — se adotada, pilhas sobem sem coletor **[proposta]**.
- Opaco; pano sem transparência [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).

## 5. Caminho de produção

1. **Original procedural (preferido):** saco = esfera achatada + torus de amarração em Blender/primitivas; pilhas empilham a peça. GLB limpo.
2. Referências CC0 de forma: Kenney City Kit (Commercial/Suburban) CC0 [EV](https://kenney.nl/assets/city-kit-commercial) (mobiliário/caixotes); OGA "LowPoly Pirate Props" (CC0; barris/caixotes — **tema pirata proibido** no resultado, só geometria de fardo) [EV](https://opengameart.org/content/lowpoly-pirate-props). Fetch OGA 403 [EV]; internos **[NV]**.
3. Buscas PT ("sacos fardos suprimentos CC0")/DE ("Säcke Ballen Vorräte CC0") → primárias EN OGA/Kenney [EV 12/12/2026]; cobertura PT/DE **[NV]**.
4. Greybox: esferas achatadas empilhadas já no cliente.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0: snapshot datado + hash antes da cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Proibido aproveitar arte "pirata" como identidade (GDD §13.5/§13.1) mesmo sob CC0 — decisão de direção registrada aqui; geometria genérica reutilizada só com autoria própria.

## 7. Acessibilidade e localização

- Forma mole (sacos) vs. rígida (tábuas do 046) + entalhe de saco: leitura de recurso sem cor.
- Sem texto/rótulo no material (fardo sem carimbo legível **[proposta]**).
- Escala 200%: boca amarrada ≥10 cm **[proposta]** legível a 8 m [NV teste].
- pt-BR no manifesto; glossário cobre "fardo (feixe amarrado)" se usado em HUD.

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris ≤ 350; sockets ±0,01 m vs. 045; `pivo_saco` por peça.
- [ ] Asset-view/debug: pilhas 3→0 distinguíveis; lado a lado com 046 em captura P&B, erro de identificação = 0 em teste com 5 observadores **[proposta de método, NV]**.
- [ ] Cliente `--minimizado`: override p/ variante Suprimentos troca pilha+entalhe sem trocar a base.
- [ ] Manifesto/hash arquivados; pendência de sim registrada (§9).

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Tipo Suprimento não existe em `PontoDeColeta` — o asset corre à frente do sim; ligar exige campo de tipo/recurso na economia (decisão fora deste briefing).
- **[NV]** Renda passiva do GDD (Delta-1) vs. canalização do sim: se passiva vencer, pilha sobe sozinha — mesma malha serve, muda o driver.
- Risco de confusão visual com destroços da barricada (040) — manter pilha baixa e ordenada (sacos alinhados).
- Alternativa: adiar p/ quando o sim emitir o tipo; até lá, manter só o entalhe+saco no asset-view.
