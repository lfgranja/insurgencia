# 041 — Ponte Provisória (estados)

| Campo | Valor |
|---|---|
| ID / arquivo | 041__ponte-provisoria-estados |
| Asset (pt-BR) | Ponte provisória construível do Artesão (Delta) — malhas por fase |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 090 (Delta/trapiche), 051 (rota temporária fecha junto — GDD §8.4) |
| Impacto no jogador | legibilidade de gameplay (pronta vs. esqueleto vs. destruída sobre a água) |
| Esforço estimado | M — 5 malhas sequenciais sobre a mesma espinha de tábuas |
| Estado no repo hoje | existe procedural (cilindro rotacionado no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Ponte Provisória do Artesão no Delta-3 (Ilha da Barca, GDD §8.4:407): atalho de 8 s
entre ilhas, duração 45 s, destrutível com 60 PV; construída com 15 Materiais
(GDD §9.3:483). No sim de `origin/dev` [EV local]: `CUSTO_PONTE_MATERIAIS=15`,
`TICKS_CONSTRUCAO_PONTE=45` (1,5 s), `PV_PONTE=60`, `TICKS_DURACAO_PONTE=1350`
(45 s); entidade `Ponte{id,dono,posicao,pv,ticks_restantes}` — **sem campo de
fase/terços nem de oscilação**. A síntese §3.1 propõe esqueleto→tábuas por terços→
pronta (oscilação ±0,02 m)/danificada/destruída flutuante [EV local] — fases são
leitura de cliente sobre `ticks_restantes`/`pv`, não estado do sim **[NV sim]**.
Sem o asset, o cilindro atual não comunica travessia segura nem expiração —
risco de o jogador cair/andar sobre água visualmente.

## 2. Direção (visual/sonora/de conteúdo)

Trapiche improvisado de madeira sobre estacas no Delta: paleta de GDD §13.3
(verde-pântano, barro, azul de água rasa `[HIPÓTESE]`), tábuas desiguais amarradas
com corda, sem coroa de ponte definitiva (pedra/concreto são ambiente P2, síntese
§1.4). **LOCKS:** mesma espinha/estacas entre fases; vão livre e largura constantes;
origem no meio do vão ao nível do tabuleiro. **EXCLUDES:** ponte de pedra em arco
(definitiva), tema pirata, texto/marca, magia/brilho; oscilação é balanço físico
de tábua, nunca aura.

## 3. Entregáveis (lista fechada)

Malhas separadas por fase (troca por sistema, sem morph):

- `ponte_esqueleto.glb` — só estacas + longarinas (antes/depois da canalização)
- `ponte_terco_1.glb` — primeiro terço de tábuas assentado
- `ponte_terco_2.glb` — dois terços assentados
- `ponte_pronta.glb` — tabuleiro completo com guarda-corda lateral
- `ponte_danificada.glb` — tábuas quebradas/flutuando inclinadas
- `ponte_destruida_flutuante.glb` — destroços boiando (efêmera; ver §9)
- espelho procedural em primitivas das 6 fases para o MVP greybox (§13.2 do GDD)

## 4. Especificações técnicas

- GLB Y-up, metros, origem `pivo_vao` no centro do vão; sem Draco/meshopt/quantização/`KHR_texture_basisu` — todos ❌ no `bevy_gltf` 0.20.1 [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Comprimento do vão: **[NV]** — nem GDD (§8.4 não dá metros) nem sim (só `posicao`) fixam o vão; arte entrega módulo-base de 6 m com `socket_extremidade_a/b` para emenda, largura útil 1,2 m **[proposta, NV sim]**.
- Tris ≤ 800/fase (alvo estendido da síntese §3 por ser estrutura) [EV local]; sem textura no MVP; PNG futuro ≤ 2048² [EV local síntese §0.3].
- Pivôs: `pivo_vao`, `pivo_estaca_a`, `pivo_estaca_b`, `socket_extremidade_a`, `socket_extremidade_b`.
- Oscilação ±0,02 m: animação procedural de cliente sobre `ponte_pronta` **[NV sim]** — o sim não emite fase nem balanço.
- **Limiares visuais de dano — proposta [NV sim]:** danificada com `1 ≤ pv ≤ 29` (<50% de 60); `pv ≤ 0` → removida pelo sim (destruída flutuante só com linger de cliente, §9). Fases de construção: cliente lê `ponte_ticks` do Artesão (0–45) — **[NV sim]** o sim não carimba a ponte com progresso.

## 5. Caminho de produção

1. **Original procedural (preferido):** Blender a partir do módulo-base, fases por subtração de tábuas; export GLB limpo [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referências CC0 (geometria apenas): OGA "Wooden Bridge" (JamesWhite, CC0, textura 256² e `.blend`) [EV](https://opengameart.org/content/wooden-bridge-0); OGA "Bridges and Stuff" (CC0, pontes/píer low-poly, texturas 128², sem UV) [EV](https://opengameart.org/content/bridges-and-stuff). Fetch direto OGA = 403 [EV]; download/nomes internos de zip e tris reais **[NV]** — "Wood Kit 1" (CC0) declara ponte modular com 4.968 tris na página [EV](https://opengameart.org/content/wood-kit-1), acima do nosso teto: referência, não fonte direta.
3. Buscas PT-BR ("ponte de madeira modelo 3D CC0…") e DE ("Holzbrücke 3D Modell CC0…") executadas ao vivo retornaram as mesmas primárias do OGA em inglês [EV 12/12/2026]; nenhuma primária PT/DE superior localizada — registrar como **[NV]** cobertura linguística.
4. Greybox: primitivas em código (estacas = cilindros, tábuas = caixas) antes do GLB.

## 6. Licença e proveniência (ação obrigatória)

- Original do projeto: manifesto §11.1 completo (hash, SPDX, autor, data) [EV local].
- Se qualquer peça CC0 for aproveitada: snapshot datado da licença da página do detentor em `LICENSES/` + hash de origem antes da cópia (§11.2) [EV local]. CC0 dispensa crédito [EV](https://kenney.nl/support) (política análoga p/ Kenney; para OGA, guardar a página).
- Nomes internos de zip ("003_bridge.zip" etc. aparecem no índice [EV], mas conteúdo/tris/download **[NV]** por 403) — não citar como verificados.
- Kenney City Kit (Roads) é CC0/90 assets [EV](https://kenney.nl/assets/city-kit-roads), porém rua ≠ ponte: entra só como linguagem de calçamento de extremidade **[NV adequação]**.

## 7. Acessibilidade e localização

- Forma antes de cor: esqueleto (sem tábuas) e destruída flutuante são inconfundíveis; pronta tem guarda-corda (contorno) — daltonismo-safe.
- Texto: nenhum no material; sinalização de rota temporária é do 051.
- Escala 200%/minimapa: extremidades ganham estacas de maior contraste **[NV teste]**.
- pt-BR nos nomes de arquivo/manifesto; "greybox" glossado em docs na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 6 GLBs validados (glTF-Validator, sem extensões proibidas) [EV local §11.2].
- [ ] Tris ≤ 800/fase; sockets coincidem ±0,01 m entre `ponte_pronta` e módulo de extremidade; pivôs conferem.
- [ ] Cliente `--minimizado`: canalizar 45 ticks mostra esqueleto→terços→pronta; `pv` 60→29 troca p/ danificada; expiração 1350 ticks remove/limpa conforme §9.
- [ ] Manifesto com hash por arquivo e licença arquivada.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Vão em metros, fases por terços, oscilação e destruída flutuante: tudo proposta de arte/síntese §3.1; o sim só guarda posição/PV/duração. Se o gameplay andar sobre a ponte, o cliente precisa de altura de tabuleiro derivada da malha **[NV]**.
- **[NV sim]** Ponte destrutível "60 PV" (GDD) vs. expiração por tempo: o visual de danificada por PV `<50%` é **[proposta]**; por tempo restante (últimos 20%) é alternativa — decidir com o spike de cliente.
- Risco de flutuação visual sobre água animada (ambiente 080–095) — validar em engine, não por render.
- Alternativa CC0 direta rejeitada no momento: tris declarados altos (Wood Kit 1) [EV] e download 403 [EV].
