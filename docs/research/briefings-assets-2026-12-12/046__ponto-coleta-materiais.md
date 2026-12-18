# 046 — Ponto de Coleta: Materiais

| Campo | Valor |
|---|---|
| ID / arquivo | 046__ponto-coleta-materiais |
| Asset (pt-BR) | Variante Materiais do ponto de coleta (pilha de tábuas e toras com entalhe) |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 045 |
| Bloqueia (IDs) | 084, 086, 089 (inserção dos pontos nas rotas Superior/Delta) |
| Impacto no jogador | legibilidade de gameplay (recurso do ponto identificado à distância) |
| Esforço estimado | S — pilhas de tábuas/toras reutilizando peças do 040 + entalhe |
| Estado no repo hoje | existe procedural genérico (cilindro amarelo único, sem variante) |

## 1. Objetivo e papel no jogo

Variante **Materiais** do ponto de coleta (síntese §3.5, P0 [EV local]): é a única
variante que o sim de `origin/dev` realmente credita — `coletar_ponto` credita
5 Materiais por ciclo de 90 ticks, estoque de 3 ciclos, recarga de 600 ticks,
alcance 1,0 m, posição única do espelho local (-4, 4) [EV local]. Materiais pagam
barricada (20) e ponte (15) (GDD §9.3) [EV local].
**Reconciliação GDD×sim:** GDD §9.3 fala em pontos neutros rendendo "3 unidades a
cada 6 s" em raio de 4 m (e +2 Materiais/pulso na tabela de recursos — variação
interna do próprio GDD) com 30 PV e respawn de 60 s; o sim implementa 5/3 s,
estoque de 3 ciclos, 20 s de recarga, 1 m, sem PV [EV local]. Este asset segue o
**sim** (pilha por ciclos) e herda a divergência do 045 — não inventar PV aqui.

## 2. Direção (visual/sonora/de conteúdo)

Pilha de canteiro: tábuas empilhadas cruzadas + 3 toras com corte visível, corda
de amarração; entalhe de tora no totem (glifo geométrico). Paleta de madeira crua
+ serragem clara no chão. **LOCKS:** mesma base/sockets do 045; altura da pilha =
ciclos restantes; entalhe só no totem (não na pilha). **EXCLUDES:** texto, logo,
ferramenta elétrica, tema pirata/tesouro, brilho de "recurso", sujeira-pornográfica (GDD §13.5).

## 3. Entregáveis (lista fechada)

Malhas separadas sobre a base do 045:

- `ponto_materiais_pilha_3.glb` — tábuas completas + toras no topo
- `ponto_materiais_pilha_2.glb` — fileira do topo retirada
- `ponto_materiais_pilha_1.glb` — só camada de toras
- `ponto_materiais_pilha_0.glb` — vazio (plataforma limpa; coincide com a do 045, entregue por completude)
- `ponto_materiais_entalhe.glb` — placa-entalhe de tora p/ `socket_icone` do totem
- espelho procedural (caixas cruzadas) greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, origem no centro da plataforma da base (045); sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Tris ≤ 300/pilha (reuso de tábuas); sem textura no MVP; PNG futuro ≤ 2048² [EV local].
- Sockets herdados: `socket_pilha`, `socket_icone` [EV local 045].
- **Mapeamento:** `ciclos_restantes` 3/2/1/0 → pilha_3…0 [EV local sim]. Limiar por ciclo completo (não contínuo) é **[proposta]** de cliente.
- Opaco default [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).

## 5. Caminho de produção

1. **Original procedural (preferido):** reutilizar tábuas do 040 em Blender/primitivas; entalhe como relevo geométrico. GLB limpo.
2. Referências CC0: OGA "Low Poly Crates And Barrels" (CC0) [EV](https://opengameart.org/content/low-poly-crates-and-barrels) e Kenney City Kit (Commercial) CC0 [EV](https://kenney.nl/assets/city-kit-commercial) — linguagem de caixote apenas. Fetch OGA 403 [EV]; internos/tris reais **[NV]**.
3. Buscas PT ("tábuas toras caixotes CC0")/DE ("Bretter Holzstämme Kisten CC0") ao vivo → primárias OGA/Kenney EN [EV 12/12/2026]; cobertura PT/DE **[NV]**.
4. Greybox imediato: pilha de caixas sobre a plataforma procedural, altura por ciclos.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0 aproveitado: snapshot datado da licença + hash antes da cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Nomes internos de zip e contagens de terceiros: **[NV]** (403) / alegações de página rotuladas [EV].

## 7. Acessibilidade e localização

- Recurso por **forma** (tábuas/toras cruzadas) + entalhe de tora; nunca só cor (evitar marrom=Suprimentos confuso — forma e entalhe diferem).
- Altura da pilha redundante com HUD; sem texto no material.
- Escala 200%: toras ≥20 cm de diâmetro **[proposta]** legíveis a 8 m [NV teste].
- pt-BR em manifesto/docs; "greybox" glossado na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris ≤ 300; sockets ±0,01 m vs. 045.
- [ ] Cliente `--minimizado`: completar ciclos no ponto (-4,4) baixa a pilha e credita 5 Materiais/ciclo [EV local]; esgotar→recarga 600 ticks→pilha_3.
- [ ] Distinguir de 047 (Suprimentos) em captura P&B a 8 m sem HUD.
- [ ] Manifesto/hash arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Posição canônica dos pontos de Materiais no mapa completo não existe no sim (só o ponto local) — malhas são móveis por `posicao`.
- **[NV]** Se a economia adotar o GDD (3/6 s, 30 PV), pilhas por ciclo viram pilhas por PV — base do 045 absorve a troca; registrar decisão pendente.
- Risco de leitura: pilha de tábuas ≈ barricada 040 — diferenciar por escala (pilha < parede 2 m) e pelo totem [NV teste em engine].
- Alternativa: só entalhe trocado + pilha genérica do 045 se o prazo apertar (degrada leitura do recurso).
