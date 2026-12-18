# 043 — Placas de Sincronia

| Campo | Valor |
|---|---|
| ID / arquivo | 043__placas-sincronia |
| Asset (pt-BR) | Conjunto de placas-laje de entrada sincronizada da Rota Central (Ilhas 2 e 3) |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 087, 088 (ambiente Central), 059 (VFX gás lacrimogêneo) |
| Impacto no jogador | legibilidade de gameplay (1–2–3 participantes e falha escalonada lidos no mundo) |
| Esforço estimado | M — laje + 3 segmentos de lâmpada + bicos de gás, estados por malha/material |
| Estado no repo hoje | ausente no mundo (só medidor de HUD no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Entrada sincronizada da Rota Central (GDD §8.3): nas Ilhas 2 e 3, três jogadores
devem sinalizar em janela de 5 s; escalonados são repelidos por gás lacrimogêneo
(8 dmg/s por 3 s) e expulsos. Critério do GDD: 3 aliados em 4,8 s iniciam; em 5,3 s,
todos repelidos. No sim de `origin/dev` [EV local]: `TICKS_JANELA_SINCRONIA=150`
(5 s), `TICKS_MEMORIA_ESCALONADA=150`, `DANO_GAS_LACRIMOGENEO=8`, `TICKS_GAS_LACRIMOGENEO=90`
(3 s), `POSICAO_EXPULSAO_SINCRONIA=(0,-6)`. **Não há struct de placa no sim** — o
estado observável é derivado de `sincronia_ticks_restantes`, do conjunto de
sinalizadores e da memória escalonada (o cliente já usa esses campos no medidor
de HUD [EV local]). A placa é a tradução diegética desse estado.
Ausente, o jogador só tem HUD — sem leitura espacial de onde pisar/sinalizar.

## 2. Direção (visual/sonora/de conteúdo)

Laje industrial 1×1 m [síntese §3.4, EV local] embutida no piso da entrada, com
3 segmentos de lâmpada física (disco âmbar/verde/vermelho embutido em metal) e
bicos de gás nas bordas (fechados). Paleta Central (GDD §13.3: cinza-concreto,
ocre, faixa vermelha de sinalização `[HIPÓTESE]`). Brilho só de lâmpada real
embutida (regra da síntese §4: sem aura/anel de energia) [EV local].
**LOCKS:** geometria da laje idêntica nos estados; segmentos são peças físicas
acesas/apagadas, nunca feixe. **EXCLUDES:** portal/holograma, texto na laje,
marca real, magia; gás não é verde (aerossol branco-cinzento baixo — VFX 055–066).

## 3. Entregáveis (lista fechada)

- `placa_sincronia_laje.glb` — laje 1×1 m + moldura + 3 alojamentos de segmento (base comum)
- `placa_sincronia_segmento.glb` — segmento de lâmpada (peça única reutilizada ×3 por placa)
- `placa_sincronia_bico.glb` — bico de gás lateral (×2 por placa, malha separada)
- estados por **material emissivo trocado + segmento visível/oculto**, sem morph:
  ociosa (0–1 sinal, segmentos apagados) / sinalizando (1–2, âmbar por participante) /
  pronta 3/3 (verde + cancela de passagem levantada) / falha (vermelho + bicos)
- `placa_sincronia_cancela.glb` — cancela física da entrada (sobe na pronta, desce na falha)
- espelho procedural (caixa baixa + discos) greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, metros, origem no centro da laje, topo rente ao piso (`pivo_laje`); sem Draco/meshopt/quantização/textura-basisu [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Emissivo: `StandardMaterial.emissive` [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html); transparência da lente, se houver, via `AlphaMode::Blend/Mask` [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html) — preferência por lente opaca difusora (sem sort de translúcidos).
- Tris ≤ 400/placa completa; sem textura no MVP.
- Pivôs: `pivo_laje`, `pivo_cancela` (rotação 0–80° **[proposta]**), `socket_bico_a/b`, `socket_segmento_1..3`.
- **Mapeamento de estado — proposta [NV sim]:** o sim não emite enum de placa; cliente deriva de `sinalizadores_sincronia.len()` (0/1/2/3) + janela/memória escalonada. Limiar "pronta 3/3" é instantâneo (desafio inicia no 3º sinal) — a cancela sobe por tempo de cliente **[NV]**.

## 5. Caminho de produção

1. **Original procedural (preferido):** laje em Blender/primitivas; segmentos e bicos como peças separadas; emissivo por material (sem textura). Export GLB limpo [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referência de linguagem: Kenney City Kit (Roads) CC0 — vias/sinalização urbana [EV](https://kenney.nl/assets/city-kit-roads); kit "City Furniture" como página separada **[NV]** (a série City ao vivo lista só Commercial/Industrial/Roads/Suburban [EV](https://kenney.nl/assets/series:City)). Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
3. OGA: nenhum item CC0 de "placa de sincronia" localizado — busca por sinalização/placas retornou placas de madeira genéricas (CC0) [EV](https://opengameart.org/content/lowpoly-wood-signs), inadequadas ao tema industrial: referência de forma apenas, download 403 **[NV]**.
4. Greybox: caixa cilíndrica baixa + 3 discos emissivos já no cliente, antes do GLB.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 completo [EV local].
- Qualquer referência CC0 aproveitada: snapshot datado da licença da página + hash antes da cópia (§11.2) [EV local].
- Não usar placas de madeira OGA como peça final (tema errado) — proveniência só se houver recorte documentado; nomes internos de zip **[NV]**.

## 7. Acessibilidade e localização

- **Nunca só cor:** contagem por segmentos físicos acesos (1, 2, 3) + posição da cancela + legenda de HUD/sonora `[sincronia — 2 participantes]` (síntese §5.2) [EV local]. Vermelho de falha acompanhado de bicos erguidos (forma).
- Daltonismo: âmbar/verde/vermelho redundantes com contagem e cancela.
- Escala 200%: segmentos ≥15 cm de diâmetro **[proposta]** legíveis a 5 m [NV teste].
- Nenhum texto/glifo no material; pt-BR na legenda de HUD (010–024).

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs no glTF-Validator; tris ≤ 400; pivôs conferem; emissivo sem textura (AlphaMode opaco conferido) [EV].
- [ ] Cliente `--minimizado`: 1 sinal→1 segmento; 2→2; 3º dentro de 150 ticks→pronta+cancela; janela expirando com 1–2→memória escalonada e próximo sinal = falha (vermelho+bicos) — espelhar `EstadoHudSincronia` atual [EV local].
- [ ] Screenshot em escala nativa sem aura/anel (regra síntese §4).
- [ ] Manifesto/hash arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Não existe entidade "placa" no sim: número de placas por entrada, seus `posicao` e a cancela são invenção de arte/cliente até o mapa Central existir (080–095). Entregar 1 placa modular reutilizável.
- **[NV sim]** Exposição pública exata do conjunto de sinalizadores/memória para o cliente de mundo (a HUD já lê campos equivalentes [EV local]) — confirmar no spike 003–007.
- Gás é VFX separado (055–066); bicos sem aerossol parecem inertes — depender do bloco de VFX p/ a falha completa.
- Alternativa: manter só medidor de HUD (atual) — aceitável no greybox, insuficiente na leitura espacial.
