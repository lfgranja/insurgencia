# 071 — Artesão (Artífice): modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 071__artesao-artifice |
| Asset (pt-BR) | Artesão (Artífice) sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (construção/armadilha/sabotagem lidas no corpo) + identidade |
| Esforço estimado | M — malha larga + avental + 2 props; 4 clipes de canalização compatíveis com tempos do GDD |
| Estado no repo hoje | ausente (avatar único; `solicitar_armadilha/barreira` existem no cliente, sem corpo de Artesão) |

## 1. Objetivo e papel no jogo

Construtor/defensor (GDD §10.3): Q Construir Barricada (canalização 1,5 s, 20 Materiais, parede 3×2 m/200 PV), W Oficina de Campo (2 s), E Armadilha Improvisada (1 s), R Sabotagem Estrutural (canalização 4 s). O corpo vende "construir com as mãos": martelar, montar, agachar para armar, forçar estrutura. Fallback sem o modelo: barricada/ponte surgem sem gesto — perde-se a leitura da canalização interrompível.

## 2. Direção

- **Silhueta:** quadrada/larga (síntese §2.2) — tronco largo, braços espessos, altura média-baixa da faixa; base estável.
- **Roupa de trabalho:** avental de lona frontal sobre camisa de manga enrolada até o antebraço, calça reforçada, botina; bolsos com peças miúdas (sem marca real).
- **Ferramenta-assinatura:** martelo na mão dominante (`Tool_R`) + bigorna-maleta de campo implantável nas costas/`Belt` (peça que abre: bloco sobre pernas dobráveis).
- LOCKS: avental fecha a silhueta frontal; martelo é a leitura nº 1 a distância (ícone 019).
- EXCLUDES: sem bigorna medieval/heráldica, sem luvas de cavaleiro, sem aura de "mestre"; nada de pobreza decorativa (§13.5) — roupa é de trabalho, limpa o bastante para ler a forma.

## 3. Entregáveis (lista fechada)

- `artesao.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1);
- props: `martelo.glb` (Tool_R), `bigorna_maleta.glb` (Back; variante aberta `bigorna_maleta_aberta` para a Oficina);
- clipes específicos ASCII: `build_channel` (Q; loop de martelada/montagem compatível com 1,5 s), `workshop_place` (W, 2 s), `trap_install` (E, agachar e armar, 1 s), `sabotage_channel` (R, 4 s), `carry_walk` (andar carregando tábua — variante de `walk` com tábua em `Tool_L/R`);
- retrato/ícone: ícone 019 (`martelo+bigorna`) + retrato busto 3/4 em 186.

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, props ≤800 tris cada, LOD1 ≤2.500; teto personagem ≤10 mil tris (GDD §14.1); textura ≤2048².
- GLB/skin/sockets conforme 030: ≤4 influências/vértice **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); ferramenta como subgrafo de junta **[EV]** (mesma URL, §3.7.3.2).
- Gestos base: KayKit *tool animations* (hammering, generic working, digging) CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; runtime `AnimationPlayer` **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- LOD por `VisibilityRange`: **[NV]** na 0.20.1 pinada (síntese §13.2) — fallback troca manual.

## 5. Caminho de produção

1. Modelar sobre manequim de 030 (folha 079): avental como peça vestível skinned (não bloco separado); 2. martelar retarget de KayKit para `build_channel` e autorar `trap_install`/`sabotage_channel`/`carry_walk`; 3. LOD1 conferido; 4. validar canalizações nos tempos do GDD (1,5 s/2 s/1 s/4 s) com interrupção por dano soltando a pose. Blender (GPL) + Bevy 0.20.1.

## 6. Licença e proveniência

Original do projeto (manifesto síntese §11) **[NV]** até autor/data/hash; gestos retargetados de KayKit = CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations (snapshot+hash por fonte). Kenney CC0 só para variação corporal **[EV]** https://kenney.nl/assets/mini-characters . Quaternius fora sem parecer **[NV jurídico]** (QAL https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Silhueta quadrada + martelo distinguem a função sem depender da cor do avental (daltonismo). Canalizações têm barra de progresso na HUD (UI 010–024): o corpo não é a única leitura do tempo.

## 8. QA — aceitação

- [ ] tris/LOD dentro do orçamento, medidos no GLB;
- [ ] `trap_install` agacha sem interpenetrar o disco da armadilha (prop 040–051 decide o raio; corpo não atravessa);
- [ ] `sabotage_channel` lê-se como forçar estrutura (não martelar parede) — revisão em screenshot;
- [ ] `carry_walk` sem tábua atravessando o corpo nas 3 escalas (034);
- [ ] ícone 019 `martelo+bigorna` legível a 16 px; retrato 186 coerente;
- [ ] §13.5: nenhum traço étnico/gênero/religioso atrelado à função; sem "pobreza decorativa".

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** LOD automático (`VisibilityRange`) na 0.20.1 — fallback manual.
- Risco: avental skinned rasgar no agachar (`trap_install`) — mitigar com *influences* extras limitadas a 4 e teste de pose extrema (034); fallback: avental em duas peças (peito fixo + saia).
- Oficina de Campo e Armadilha como props de mundo são IDs do bloco 040–051/100–110; aqui só o corpo/ferramenta.
