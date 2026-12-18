# 044 — Marcador de Estado da Ilha

| Campo | Valor |
|---|---|
| ID / arquivo | 044__marcador-estado-ilha |
| Asset (pt-BR) | Placa-obelisco de estado da ilha (Latente→Reconvertido) com barra segmentada |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003, 042 (conversão acende o estado) |
| Bloqueia (IDs) | 049 (painel de Resistência compartilha a linguagem segmentada), 051 (bandeira segue o estado) |
| Impacto no jogador | legibilidade de gameplay (estado da ilha lido no mundo, sem abrir o mapa) |
| Esforço estimado | M — obelisco único + 6 faces-símbolo intercambiáveis + barra de 6 segmentos |
| Estado no repo hoje | ausente no mundo (estado de ilha só no HUD/mapa do cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Traduzir no mundo os estados do Desafio de Ilha do GDD §9.1: Latente
(`ilha_bloqueada`) / Preparado (`terreno_preparado`) / Ativo (`desafio_iniciado`) /
Contestado (`contestacao`) / Convertido (`ilha_convertida`) / Reconvertido
(`ilha_perdida`), com feedback visível por estado [EV local GDD].
**Divergência GDD×sim (central deste asset):** a struct `Ilha` do sim de
`origin/dev` só guarda `id`, `controlada: bool` e `controle_ticks` (300 ticks p/
controlar) [EV local] — não há Latente/Preparado/Ativo/Contestado/Reconvertido
implementados. Logo, hoje só 2 estados são ligáveis (não-controlada/controlada);
os outros 4 dependem de expansão do sim **[NV sim]**. A arte entrega as 6 faces
para o asset não precisar de retrabalho quando o sim crescer.
Síntese §3.6: placa-obelisco, símbolo entalhado por estado + barra segmentada,
forma+número daltonismo-safe, P0 [EV local].

## 2. Direção (visual/sonora/de conteúdo)

Obelisco de pedra/concreto ~1,8 m × 0,4 m com nicho para placa-símbolo trocável e
barra horizontal de 6 blocos na base. Silhueta muda por estado (símbolo em relevo:
espiral=Latente, bandeira hasteada=Preparado, roda=Ativo, trinca=Contestado,
sol nascente=Convertido, seta reversa=Reconvertido — glifos geométricos originais).
**LOCKS:** corpo do obelisco idêntico; símbolo é malha separada encaixada no nicho;
barra segmentada sempre visível. **EXCLUDES:** texto corrido/letreiro, brasão real,
magia/aura, cor como único sinal, referência a artista vivo (GDD §13.5).

## 3. Entregáveis (lista fechada)

- `marcador_ilha_obelisco.glb` — corpo + nicho + barra de 6 segmentos (base comum, 1 por ilha)
- `marcador_ilha_face_latente.glb` — símbolo em relevo (malha separada)
- `marcador_ilha_face_preparado.glb`
- `marcador_ilha_face_ativo.glb`
- `marcador_ilha_face_contestado.glb`
- `marcador_ilha_face_convertido.glb`
- `marcador_ilha_face_reconvertido.glb`
- `marcador_ilha_segmento.glb` — bloco da barra (peça única ×6; aceso/apagado por material)
- espelho procedural (caixa alta + placa) greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, metros, origem na base; sem Draco/meshopt/quantização/textura-basisu [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Tris ≤ 600 (obelisco+faca) / ≤ 150 por face; sem textura no MVP, relevo geométrico; PNG futuro ≤ 2048² [EV local].
- Pivôs: `pivo_obelisco`, `socket_face`, `socket_segmento_1..6`.
- Barra segmentada: nº de segmentos acesos = posição na cadeia de 6 estados **[proposta]** — o sim atual não emite índice de estado **[NV sim]**; cliente deriva `controlada` (0 ou 6) até haver enum.
- Opaco; `AlphaMode::Opaque` default [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html). Emissivo leve só nos segmentos acesos via `emissive` [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html).

## 5. Caminho de produção

1. **Original procedural (preferido):** obelisco em Blender/primitivas; faces como extrusões de glifos desenhados em vetor próprio (Inkscape/Blender), export GLB limpo.
2. Referências CC0 de forma de placa: OGA "Wooden Sign" (CC0) [EV](https://opengameart.org/content/wooden-sign) e "Lowpoly Wood Signs" (CC0, 13 placas) [EV](https://opengameart.org/content/lowpoly-wood-signs); Kenney City Kit (Commercial) CC0/50 assets p/ linguagem de mobiliário urbano [EV](https://kenney.nl/assets/city-kit-commercial). Download OGA = 403 [EV]; internos **[NV]**.
3. Buscas PT-BR/DE por "placa/obelisco sinalização CC0" convergiram p/ as mesmas primárias EN [EV 12/12/2026] — cobertura PT/DE **[NV]**.
4. Greybox: caixa + placa inclinada trocando cor/forma por `controlada`.

## 6. Licença e proveniência (ação obrigatória)

- Original (glifos próprios): manifesto §11.1 completo [EV local].
- Referência CC0 aproveitada: snapshot datado da licença + hash antes da cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Nomes internos de zip OGA: **[NV]**.

## 7. Acessibilidade e localização

- Forma+número: cada estado tem glifo distinto **e** posição distintas na barra (1–6) — daltonismo-safe; nunca só cor.
- Legenda equivalente na HUD/mapa já existente; asset sem texto.
- Escala 200%: glifo principal ≥30 cm de altura **[proposta]** legível a 6 m [NV teste].
- pt-BR: nomes de estado do GDD §9.1 no manifesto; nenhum glifo estrangeiro no material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 8 GLBs no glTF-Validator; tris dentro dos tetos; `socket_face`/segmentos coincidem ±0,01 m.
- [ ] Cliente `--minimizado`: `controlada=false→true` troca face+barra (0→6 segmentos na ligação atual); demais faces testáveis por override de debug **[NV API de debug]**.
- [ ] Teste daltonismo: distinguir Latente de Reconvertido só por silhueta/barra (captura P&B).
- [ ] Manifesto/hash/licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** 4 dos 6 estados não existem no sim — faces Preparado/Ativo/Contestado/Reconvertido são **[proposta]** ancoradas no GDD §9.1; se o sim nunca os emitir, o asset degrada p/ 2 faces sem retrabalho do corpo.
- **[NV]** Nº de marcadores (12 ilhas do mapa completo [EV síntese §1] vs. 4 do espelho local [EV local]) — corpo reutilizável ×N, sem custo por ilha.
- Risco de poluição visual se cada ilha tiver obelisco grande — validar escala em engine (080–095).
- Alternativa: placa baixa de chão (mais barata) se o obelisco competir com props de desafio.
