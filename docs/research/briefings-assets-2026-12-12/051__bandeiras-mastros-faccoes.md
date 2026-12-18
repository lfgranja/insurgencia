# 051 — Bandeiras e Mastros das Facções

| Campo | Valor |
|---|---|
| ID / arquivo | 051__bandeiras-mastros-faccoes |
| Asset (pt-BR) | Mastros e bandeiras neutra/Comuna/Corporação (tecidos por estado de ilha e por nó) |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P1 |
| Depende de (IDs) | 001, 003, 044 (estado da ilha), 049 (`socket_bandeira` dos nós) |
| Bloqueia (IDs) | 049 (toque final dos mastros dos nós, síntese §1.5) |
| Impacto no jogador | identidade/legibilidade (de quem é a ilha, lido do horizonte) |
| Esforço estimado | M — mastro comum + tecido em 6 segmentos com onda procedural × 3 estados |
| Estado no repo hoje | ausente (nenhum mastro/bandeira no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Marcadores de facção sobre ilhas e nós: no GDD §9.1, Preparado exibe "bandeira da
Comuna", Convertido veste "cores da Comuna" e Reconvertido mostra "indicador da
Corporação" [EV local GDD]. Síntese §3.6: mastro neutro (tecido enrolado) /
Comuna (terracota, desfralda) / Corporação (grafite + listra), tecido em
6 segmentos com pivôs, onda procedural, P1 [EV local]; §1.5: mastros dos Nós com
tecido trocável por material de equipe [EV local].
**Divergência sim:** `Ilha{controlada: bool}` é o único sinal ligável [EV local] —
não há estado Preparado/Reconvertido nem "equipe da ilha" no sim **[NV sim]**;
o cliente deriva neutra/Comuna hoje e Corporação quando houver reconversão.
Ausente, ilhas convertidas não têm presença territorial visível à distância.

## 2. Direção (visual/sonora/de conteúdo)

Mastro de madeira/metal reaproveitado (~4 m **[proposta]**) com pano retangular:
neutra enrolada no mastro (volume, não plano), Comuna desfraldada terracota com
faixa geométrica simples, Corporação grafite com listra horizontal. Sem brasão
textual (forma geométrica bordada, não logo real). **LOCKS:** mastro, pivôs de
segmento e dimensões do pano idênticos nos 3 estados; só malha de tecido/material
muda. **EXCLUDES:** bandeira nacional/real, texto/slogan no pano, hino visual,
magia/ondulação sobrenatural (onda é vento procedural), referência a artista vivo; 
evitar vermelho-só como sinal (daltonismo: forma + enrolamento distinguem).

## 3. Entregáveis (lista fechada)

- `mastro_faccao_mastro.glb` — poste + travessa + base (comum, 1 por ilha/nó)
- `bandeira_neutra_enrolada.glb` — tecido enrolado no poste (malha separada)
- `bandeira_comuna.glb` — pano terracota desfraldado, 6 segmentos com pivôs
- `bandeira_corporacao.glb` — pano grafite+listra, 6 segmentos com pivôs
- `bandeira_segmento.glb` — peça de segmento reutilizável (monta os 2 panos desfraldados)
- espelho procedural greybox §13.2 (cilindro + plano segmentado animado por rotação)

## 4. Especificações técnicas

- GLB Y-up, metros, origem na base do mastro; sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Pivôs nomeados `pivo_segmento_01`…`pivo_segmento_06` encadeados a partir de `socket_pano`; onda procedural de cliente por rotação incremental **[NV sim]** (o sim não emite vento/fase).
- Tris ≤ 300 (mastro+segmentos); tecido `double_sided` p/ ler dos dois lados [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html); sem textura no MVP; PNG futuro ≤ 2048² [EV local].
- **Estados ↔ sim:** `controlada=false`→neutra enrolada; `true`→Comuna desfraldada [EV local sim, 2 estados]. Corporação = **[proposta, NV sim]** até existir reconversão. Dano: bandeiras **não têm PV** no sim/GDD como entidades — nenhum limiar de dano; "danificada" seria invenção **[NV]** e não entra.
- Opaco (`AlphaMode::Opaque`) [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).

## 5. Caminho de produção

1. **Original procedural (preferido):** mastro em primitivas/Blender; segmentos como planos encadeados com pivôs; onda por sistema de cliente (sem animação embutida no GLB — o loader suporta animações glTF, mas a onda procedural é mais barata de variar [NV decisão de engine]).
2. Referências CC0: OGA "LowPoly Pirate Props" (CC0; declara 3 bandeiras com material separado p/ animação + 1 quebrada) [EV](https://opengameart.org/content/lowpoly-pirate-props) — **tema pirata proibido** no resultado; reutilizar só a ideia de segmento/material separado. OGA "Forest/Winter Arena Pack" (CC0; bandeiras animadas) [EV](https://opengameart.org/content/forest-low-poly-toon-battle-arena-tower-defense-pack) — referência de contagem de peças. Fetch OGA 403 [EV]; internos/tris **[NV]**.
3. Kenney City Kit (Commercial) CC0 p/ linguagem de mobiliário urbano [EV](https://kenney.nl/assets/city-kit-commercial); kit próprio de bandeiras **[NV]**.
4. Buscas PT ("bandeira mastro CC0 low poly")/DE ("Flagge Fahne Mast CC0 low poly") → primárias EN OGA/Kenney [EV 12/12/2026]; cobertura PT/DE **[NV]**.
5. Greybox: cilindro + plano em 6 caixas finas com rotação senoidal já no cliente.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0 aproveitado como referência/recorte: snapshot datado da licença + hash antes da cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Proibido importar pano com brasão/marca real mesmo sob CC0 (direção §2).

## 7. Acessibilidade e localização

- Estado por **forma** (enrolado/desfraldado) + posição do 044, nunca só terracota-vs-grafite (daltonismo): neutra = volume junto ao poste; Comuna/Corporação diferem por listra (geometria) [proposta].
- Sem texto no pano; legenda de HUD p/ reconversão quando existir.
- Escala 200%: mastro legível no horizonte a ≥30 m **[proposta]** [NV teste]; minimapa usa cor de material, não do pano.
- pt-BR no manifesto; nomes de facção seguem o GDD (Comuna/Corporação).

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris ≤ 300; pivôs `pivo_segmento_01..06` presentes e encadeados sem gap >0,01 m em repouso.
- [ ] Cliente `--minimizado`: `controlada` alterna neutra↔Comuna (troca de malha, sem morph); onda procedural contínua sem interpenetrar o mastro; `socket_pano` encaixa nos `socket_bandeira` do 049.
- [ ] Captura P&B: enrolada × desfraldada distinguíveis a 30 m [NV distância-alvo].
- [ ] Manifesto/hash arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Corporação/Reconvertido e equipe da ilha não existem no sim — tecido grafite é malha pronta aguardando estado.
- **[NV]** Onda procedural × vento do ambiente (080–095) pode dessincronizar entre ilhas — aceitar fase por ilha ou unificar no spike.
- Risco político-visual: pano com listra pode ser lido como bandeira real — revisão de forma no QA (geometria abstrata basta).
- Alternativa: se onda procedural custar caro, pano rígido levemente inclinado (neutra desfraldada estática) preserva a leitura de facção.
