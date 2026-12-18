# 042 — Alavancas da Montanha (×3)

| Campo | Valor |
|---|---|
| ID / arquivo | 042__alavancas-montanha |
| Asset (pt-BR) | Três alavancas físicas do Desafio da Ilha da Montanha e seus estados |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 085, 086 (Montanha/rota Superior), 044 (ilha convertida acende o marcador) |
| Impacto no jogador | legibilidade de gameplay (ordem 1-2-3 e erro-reset lidos por forma) |
| Esforço estimado | S — 1 base reutilizável + haste articulada + entalhes I/II/III |
| Estado no repo hoje | existe procedural (haste+pomo estático no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Desafio solo da Ilha da Montanha (Rota Superior, GDD §8.2:376): 3 alavancas na
ordem correta; erro reinicia as 3. No sim de `origin/dev` [EV local]:
`TOTAL_ALAVANCAS=3`, `ALCANCE_ALAVANCA_M=2.0`, `TICKS_JANELA_ALAVANCA=240` (8 s entre
passos), `TICKS_REINICIO_ALAVANCA=60` (2 s de bloqueio), `TICKS_LIMITE_ALAVANCA=1350`
(orçamento 45 s); ordem crescente por `id`; acionar fora de ordem zera `progresso`
e bloqueia 60 ticks; completar as 3 captura a ilha (`ilha_convertida`). Proximidade
a ≤2 m é a permissão (GDD:917, citado no código) [EV local].
Divergência GDD×sim: o GDD promete "+2 guardas" após erro (§8.2:381) — o sim de
`origin/dev` **não** adiciona guardas nesse caminho (só reset+bloqueio) [EV local
`avancar_desafios_alavanca`/`aplicar_sinalizar_alavanca`]. O visual não deve
prometer reforço que o sim não spawna.
Hoje o cliente desenha haste+pomo âmbar sem rotação por estado [EV local]:
neutra/acionada/erro são indistinguíveis no mundo.

## 2. Direção (visual/sonora/de conteúdo)

Mecanismo de mineração/montanha: base de pedra com trilho de ferro, haste com
pomo de madeira, entalhe numerado gravado (I/II/III — algarismo romano é forma,
não texto corrido). Paleta Montanha da síntese §1.2 (rocha, neblina) [EV local];
ferro grafite + pomo ocre gasto. **LOCKS:** mesma base/haste entre as 3; número do
entalhe por peça (peças fisicamente distintas, não textura trocada); ângulos
±35° simétricos. **EXCLUDES:** alavanca "mágica"/elétrica, luz de status colorida
como única leitura, texto de placa, marca real, estereótipo de mineração.

## 3. Entregáveis (lista fechada)

Uma malha de base + haste articulada reutilizável por alavanca; estados por pivô e acessórios, **não** por morph:

- `alavanca_base.glb` — pedestal de pedra + caixa de ferro + trilho (1 unidade reutilizável ×3)
- `alavanca_haste.glb` — haste+pomo com pivô na base (peça móvel; neutra −35°, acionada +35° por rotação do pivô)
- `alavanca_entalhe_1.glb` — placa de entalhe "I" (malha separada)
- `alavanca_entalhe_2.glb` — placa de entalhe "II"
- `alavanca_entalhe_3.glb` — placa de entalhe "III"
- `alavanca_trava.glb` — lingueta de trava visível no estado acionado/erro (malha separada)
- espelho procedural (cilindro+esfera atuais) com rotação por estado, greybox §13.2

## 4. Especificações técnicas

- GLB Y-up, metros, origem no centro da base; sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Altura total ~1,1 m **[proposta]** (GDD/sim não fixam metros da peça [NV]); haste útil 0,8 m.
- Pivô nomeado `pivo_haste` na articulação; rotação alvo −35° (neutra) / +35° (acionada) — ângulos da síntese §3.4 [EV local], rotação é de cliente **[NV sim]** (o sim guarda só `progresso`, `bloqueado_ticks`, `ticks_janela`, `ticks_restantes`, `capturada`).
- Tris ≤ 300/peça; sem textura no MVP (entalhe é geometria), PNG futuro ≤ 2048² [EV local].
- Erro-reset em cascata: sequência visual haste cai + trava pisca **[proposta, NV sim]** — sim só expõe bloqueio de 60 ticks; a cascata é coreografia de cliente.

## 5. Caminho de produção

1. **Original procedural (preferido):** base em Blender (caixa+pedra chanfrada) ou primitivas Bevy; entalhes como caixas finas em relevo (sem textura de texto). GLB sem extensões proibidas [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referências CC0 de linguagem, não de peça pronta: Kenney City Kit (Roads) CC0/90 assets [EV](https://kenney.nl/assets/city-kit-roads) (mobiliário urbano) e OGA "Wooden Sign"/"Lowpoly Wood Signs" (CC0) [EV](https://opengameart.org/content/wooden-sign) [EV](https://opengameart.org/content/lowpoly-wood-signs) para placa de entalhe em madeira. Download OGA = 403 direto [EV]; conteúdo interno **[NV]**.
3. Nenhuma primária PT/DE localizada para "alavanca" 3D CC0 nas buscas ao vivo (resultados convergiram p/ OGA/Kenney EN) **[NV cobertura]**.
4. Greybox imediato: rotacionar a haste atual por `DesafioAlavanca.progresso/bloqueado_ticks` já no cliente, antes do GLB.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 (id/caminho/licença SPDX/hash/autor/data/verificação) [EV local].
- Se usar referência Kenney/OGA CC0: snapshot datado da licença na página do detentor + registro antes da cópia (§11.2 fail-closed) [EV local]; Kenney CC0 sem atribuição obrigatória [EV](https://kenney.nl/support).
- Nomes internos de zip e tris de kits alheios: **[NV]** (403) — declarar só o que a página afirma.

## 7. Acessibilidade e localização

- Leitura por **forma+ângulo+número romano em relevo**, nunca só cor (daltonismo): neutra inclinada p/ trás, acionada p/ frente com trava, erro = todas caem.
- Legenda/HUD existente (`alavanca_reiniciada:<ilha>` no sim [EV local]) espelha o reset; asset não carrega texto.
- Escala 200%: entalhes com relevo ≥2 cm **[proposta]** distinguíveis a 3 m [NV teste].
- pt-BR: "greybox" glossado em docs; nenhum glifo estranho no material.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Base+haste+3 entalhes+trava validados no glTF-Validator; tris ≤ 300/peça; `pivo_haste` presente e rotação ±35° ±1° sem interpenetrar a caixa.
- [ ] Cliente `--minimizado`: sequência correta (ids 1→2→3) levanta cada haste e trava; erro derruba as três e respeita bloqueio de 60 ticks; janela de 240 ticks expirada reseta.
- [ ] Entalhes legíveis por silhueta a 16 px (teste de minimapa) [NV método — definir no spike 003–007].
- [ ] Manifesto/hash/licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** "+2 guardas no erro" (GDD §8.2) não existe no sim atual — não desenhar reforço; se entrar no sim, é VFX/ambiente, não desta peça.
- **[NV sim]** Posições locais do protótipo (`POSICOES_ALAVANCAS_LOCAIS`) ≠ mapa canônico da Montanha (GDD raio 120 m no aqueduto; alavancas sem metros) — peça é móvel por `posicao`.
- Risco: haste rotacionada em cliente pode dessincronizar de `progresso` em replay — reconciliar por `id` como os marcadores atuais [EV local].
- Alternativa mínima: manter haste+pomo procedural com rotação (custo S) se o GLB atrasar.
