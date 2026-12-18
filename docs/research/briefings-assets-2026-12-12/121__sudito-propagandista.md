# 121 — Súdito Propagandista

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 121__sudito-propagandista |
| Asset (pt-BR) | Súdito Propagandista (alforje de panfletos) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações), 070–075 (base Comuna) |
| Bloqueia (IDs) | — (habilita o teste visual do critério de aceite de Súditos, GDD §9.2) |
| Impacto no jogador | legibilidade de gameplay (quem panfleta = convertido/parado de atacar) |
| Esforço estimado | M — corpo reduzido + 2 clipes originais sobre biblioteca existente |
| Estado no repo hoje | ausente (Súditos existem só na simulação/HUD-texto — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Súdito (NPC — personagem não-jogador controlado pelo servidor, GDD §10.1) cuja função é panfletar: ao ser alcançado pela Propaganda do Intelectual (GDD §10.2 W; área de 6 m, 4 s de exposição, converte até 3 Súditos, GDD §9.2 [HIPÓTESE]), para de atacar estruturas e passa a distribuir panfletos, convertendo passivamente as defesas da ilha. Ilha convertida emite "Súditos panfletando" como feedback visível (GDD §9.1). Sem este modelo, conversão é invisível — o jogador não lê o efeito da habilidade. Fallback greybox: Súdito-trabalhador (bloco 070–079) com alforje trocado.

## 2. Direção (visual/sonora/de conteúdo)

RI-HUM-01 reduzido (síntese §2.4); silhueta de trabalho simples — alforje de panfletos ao ombro como prop-assinatura, pilha de papéis sem texto legível (texto de panfleto é do sistema de cartazes, bloco 178–189). Conversão lê-se por **troca de faixa/prop** (faixa de equipe física + gesto de distribuir), nunca por aura/brilho (GDD §13.5 proíbe iconografia de "escolhido"). LOCKS: mesma base corporal do Súdito-trabalhador, paleta neutra de trabalho. EXCLUDES: estereótipo de "panfleteiro" por etnia/gênero/religião, texto legível em IA, marca real, magia.

## 3. Entregáveis (lista fechada)

- Corpo+roupa do Súdito Propagandista (RI-HUM-01 reduzido) — LOD0 ≤2.500 tris / LOD1 simplificado
- Alforje de panfletos ao ombro (prop separada, socket `Back`) — ≤300 tris
- Pilha de panfletos em branco no alforje (geometria própria, sem texto) — ≤100 tris
- Faixas geométricas neutra / Comuna / Corporação (troca visual da conversão, 3 peças)
- Clipe original `leaflet_distribute_loop` (loop in-place, distribuir e virar a página)
- Clipe original `leaflet_throw` variante súdito (arremesso curto, reaproveita família de 031)
- Clipe `idle` e `walk` retargetados de 031 (sem root motion)

## 4. Especificações técnicas

- `.glb` único, sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Teto ≤2.500 tris corpo+roupa (síntese §2.4); textura ≤2048²; origem nos pés, escala normalizada 1,55–1,85 m (síntese §2.1).
- Panfletos como geometria: folhas empilhadas destacáveis por socket `Tool_R` durante `leaflet_distribute_loop`; nenhum texto rasterizado neste asset.

## 5. Caminho de produção

1. Base RI-HUM-01 (030) reduzida; alforje/pilha modelados no Blender como props próprios.
2. Clipes comuns retargetados da KayKit Character Animations (CC0, GLTF/FBX, sets de ferramenta/movimento [EV] — https://kaylousberg.itch.io/kaykit-character-animations ); `leaflet_distribute_loop` original obrigatório (síntese §2.1).
3. Referência de acessórios/proporção: Kenney Blocky Characters (CC0 [EV] — https://kenney.nl/assets/blocky-characters ) e Kenney Mini Characters (CC0 [EV] — https://kenney.nl/assets/mini-characters ), página de suporte CC0 [EV] — https://kenney.nl/support .
4. Greybox provisório: Súdito-trabalhador de 070–079 recolorido só de faixa, marcado como tal no manifesto.

## 6. Licença e proveniência (ação obrigatória)

- Corpo/props/clipes originais: cessão FOSS do projeto no manifesto (§11 da síntese).
- Clipes retargetados KayKit: CC0-1.0 [EV URL do §5]; snapshot datado em `LICENSES/` antes do download; **não** redistribuir o zip KayKit como pacote.
- Kenney (só referência): CC0-1.0 [EV URLs do §5].
- **[NV]** inventário pós-download (nomes/tris exatos dos clipes escolhidos) antes de travar a lista.

## 7. Acessibilidade e localização

- Conversão lida por troca de faixa geométrica + gesto (`leaflet_distribute_loop`), nunca só cor — daltonismo-seguro.
- Ícone do Súdito propagandista (papéis, síntese §2.6) forma+número no HUD, escala 200%.
- Sem texto embutido no modelo; legendas de estado ("convertido") em pt-BR no HUD (bloco 030–035/200+), com glossário se termo estrangeiro aparecer.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ≤2.500 tris LOD0; glTF-Validator limpo; sem extensões proibidas.
- [ ] Em cena: Súdito panfletando é distinguível do trabalhador a 12 m pela silhueta + alforje.
- [ ] Troca de faixa neutra→Comuna visível sem depender da cor (teste em escala de cinza no screenshot).
- [ ] `leaflet_distribute_loop` sem deslizamento de pé e sem atravessar o alforje (inspeção em engine).
- [ ] Manifesto + snapshot de licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** retarget KayKit → RI-HUM-01 no Bevy 0.20.1 (spike 003/004): se o retarget falhar, clipes comuns viram originais (custo sobe de M para L).
- Risco: panfletos pegando no corpo no loop — mitigar com socket e teste de interpenetração no QA.
- Alternativa: propagandista como variante de roupa do Súdito-trabalhador (mesmo corpo, troca alforje+faixa) se o orçamento P1 apertar.
