# 073 — Camponês (Coletor/Miliciano): modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 073__campones-coletor |
| Asset (pt-BR) | Camponês (Coletor/Miliciano) sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (coleta/renda e postura de enxada lidas no corpo) |
| Esforço estimado | M — silhueta baixa/larga + enxada/saco; 4 clipes próprios |
| Estado no repo hoje | ausente (coleta existe no sim/cliente; avatar é o mesmo cone para todos) |

## 1. Objetivo e papel no jogo

Geração de renda/absorção (GDD §10.5): Q Coleta Eficiente (passiva +25% em ponto neutro; ativa dobra a taxa por 5 s), W Ferramentas Agrícolas (alterna postura Enxada ↔ Familiaridade com o Terreno), E Resiliência (passiva, regenera junto a recurso natural), R A Revolta (milícia de 3 Súditos por 12 s). O corpo vende trabalho com a terra: cavar/coletar baixo, carregar ao ombro, chamar gente. Fallback sem o modelo: coleta sem gesto de coleta (o `collect_channel` de 033 sobre corpo genérico ainda lê, mas a função não se reconhece).

## 2. Direção

- **Silhueta:** baixa/larga (síntese §2.2) — pernas e quadril largos, altura baixa-média da faixa, eixo inclinado para a terra quando trabalha.
- **Roupa de trabalho:** camisa/lona de trabalho clara dessaturada com remendos funcionais (bolsos), calça de trabalho, botina de campo; lenço/proteção de pescoço como peça neutra opcional (nunca marcador cultural/religioso).
- **Ferramenta-assinatura:** enxada ao ombro (`Back`/`Tool_R` alternável pela postura W) + alforje/saco de coleta na lateral (`Belt_L`).
- LOCKS: enxada ao ombro em repouso (leitura nº 1); saco cheio muda volume por estado de carga (malha trocada, não morph — convenção da síntese §3).
- EXCLUDES: sem chapéu caipira caricato, sem "camponês folclórico" (§13.5: é trabalhador rural contemporâneo de função material, não figura de museu); sem enxada como arma medieval.

## 3. Entregáveis (lista fechada)

- `campones.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1);
- props: `enxada.glb` (Tool_R/Back), `alforje_saco.glb` (`Belt_L`; variantes `alforje_vazio`/`alforje_cheio` por troca de malha);
- clipes ASCII: `collect_channel` (Q, de 033 — variante com saco), `hoe_swing_low` (W postura Enxada, golpe baixo), `hoe_shoulder_toggle` (W troca de postura, ombro↔mão), `terrain_stride` (W postura Familiaridade, passada de campo), `call_militia` (R, 1 s, gesto de reunir);
- retrato/ícone: ícone 019 (`enxada+alforje`) + retrato 186.

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, props ≤800 cada, LOD1 ≤2.500; teto ≤10 mil tris (GDD §14.1).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); sockets 030.
- Gestos base: KayKit *tool animations* (digging/generic working) CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; complementar com Kenney Mini Characters CC0 para variação **[EV]** https://kenney.nl/assets/mini-characters . Runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- LOD automático: **[NV]** `VisibilityRange` 0.20.1 (síntese §13.2), fallback troca manual.

## 5. Caminho de produção

1. Silhueta sobre 030 (folha 079); 2. retargetar base de cavar do KayKit para `hoe_swing_low`; autorar `hoe_shoulder_toggle`, `terrain_stride`, `call_militia`; 3. saco em 2 malhas por troca de estado; 4. validar `collect_channel` junto a ponto de coleta (prop do bloco 040–051) sem atravessar o totem. Blender + Bevy minimizado.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11); gestos retargetados KayKit/Kenney = CC0 **[EV]** URLs §4, snapshot+hash por fonte. Quaternius fora sem parecer **[NV jurídico]** (QAL **[EV]** https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1). Referência fotográfica de trabalho rural: estudo interno apenas, nunca textura incorporada.

## 7. Acessibilidade e localização

Enxada ao ombro + saco identificam a função sem cor (daltonismo); posturas W distinguem-se por posição da ferramenta (mão vs. ombro), não por faixa colorida. Sem texto no asset.

## 8. QA — aceitação

- [ ] tris/LOD no orçamento medidos;
- [ ] troca de postura W visível em 1 frame de leitura (ferramenta muda de lugar) nas 3 escalas (034);
- [ ] `collect_channel` não atravessa totem/caixotes do ponto de coleta;
- [ ] saco cheio/vazio trocam sem salto de origem no `Belt_L`;
- [ ] ícone 019 `enxada+alforje` legível a 16 px; retrato 186 coerente;
- [ ] §13.5: nenhum estereótipo folclórico/étnico/religioso (revisão registrada).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** pontos de coleta GDD × sim divergem (síntese §3.5) — a pose de coleta valida contra o alcance final após reconciliação §0.1.
- Risco: `hoe_swing_low` confundir com `dig_work` genérico (031) — diferenciar por amplitude baixa + saco; se falhar no teste cego, `dig_work` não é usado para esta função.
- Milicianos invocados pela R são Súdito Miliciano (bloco 120–131), não este modelo.
