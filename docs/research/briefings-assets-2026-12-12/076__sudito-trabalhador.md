# 076 — Súdito Trabalhador (RI-HUM-01 reduzido)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 076__sudito-trabalhador |
| Asset (pt-BR) | Súdito Trabalhador sobre RI-HUM-01 |
| Categoria | personagem (PNJ) |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (multidão trabalhadora × combatentes; conversão visível) |
| Esforço estimado | S — redução de malha sobre RI-HUM-01 + faixa trocável; sem clipes novos além de 033 |
| Estado no repo hoje | ausente como modelo (súditos existem no sim/espelho e na HUD-texto; sem corpo no cliente) |

## 1. Objetivo e papel no jogo

Trabalhador não-combatente da ilha (síntese §2.4): carrega, trabalha em ciclo e é o alvo da conversão por Propaganda (GDD §10.2-W) e do Discurso Inspirador. A conversão lê-se pela troca de faixa/prop e pelo gesto de distribuir papel (`leaflet_distribute`, 033) — o corpo não muda de esqueleto. Fallback sem o modelo: súditos invisíveis com contador na HUD (a tomada da ilha perde sua massa humana).

## 2. Direção

- **Silhueta:** trabalhador comum, **sem** silhueta de função jogável (não confundir com Camponês 073 nem com Miliciano): postura curvada de carga, passo curto; escala na faixa baixa do RI-HUM-01 (variação dentro de 1,55–1,85 m permitida entre instâncias por raiz).
- **Roupa de trabalho:** uma roupa de trabalho única e dessaturada (camisa/lona + calça), **faixa de facção trocável** (peça geométrica; estado convertido = cor/faixa da Comuna — síntese §2.4: "conversão troca só faixa/prop").
- **Ferramenta-assinatura:** alforje/saco de carga (`Belt_L`, variante por estado) — nunca arma, nunca ferramenta de função jogável.
- LOCKS: mesma malha nos dois estados; só faixa/prop mudam.
- EXCLUDES: sem rosto de servo, sem roupas rotas por decoração (§13.5: precariedade é condição a transformar, não cenário exótico); sem etnia/gênero/religião codificando submissão — variação corporal ortogonal (120–131).

## 3. Entregáveis (lista fechada)

- `sudito_trabalhador.glb` — corpo+roupa reduzidos sobre RI-HUM-01 (LOD0 único, ≤2.500 tris; sem LOD1 próprio por ser o piso P0);
- props/estados: `alforje_sudito.glb` (Belt_L), `faixa_*` como material trocável (latente/convertido — malha única, material por estado; se material por troca não bastar, 2 GLBs de faixa);
- clipes ASCII (todos de 031/033, sem clipe novo): `idle`, `walk`, `carry_walk`, `work_loop`, `cough_recoil`, `leaflet_distribute`;
- retrato/ícone: ícone 019 (`trabalhador (alforje)`, síntese §2.6); retrato 186 só se virar PNJ nomeado (P2) — **não** entregar retrato individual genérico.

## 4. Especificações técnicas

- Orçamento (síntese §2.4): ≤2.500 tris corpo+roupa; textura ≤2048² (compartilhada com atlas do elenco se houver **[NV]** decisão de atlas).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); mesmo esqueleto de 030 (retarget zero).
- Clipes: `carry_walk` definido em 071 (variante com carga) e `work_loop` como loop de trabalho genérico — **[proposta]** reutilizar `tool_work` (031) como `work_loop` se a leitura bastar (034 decide); `cough_recoil`/`leaflet_distribute` de 033.
- Carga de referência GDD §14.1: 30–40 Súditos + até 20 PNJs/ilhas a 60 FPS — **[NV]** desempenho real na 0.20.1 (spikes 003–007); este modelo é o piso de custo.

## 5. Caminho de produção

1. Derivar do manequim 030 com malha mais simples e roupa única; 2. faixa como segundo material (sem duplicar malha); 3. validar `work_loop`/`carry_walk`/`cough_recoil` com alforje; 4. teste de multidão: 10 instâncias em cena minimizada (leitura + FPS relativo). Blender + Bevy 0.20.1.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11). Se a roupa derivar de Kenney Mini Characters (CC0 **[EV]** https://kenney.nl/assets/mini-characters ), snapshot+hash da fonte no manifesto; KayKit se aplica só via clipes 031/033. Quaternius fora sem parecer **[NV jurídico]** (QAL https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Estado convertido não se lê só por cor: faixa troca **+ gesto** `leaflet_distribute` + prop (alforje de papéis) — redundância para daltonismo. Sem texto no corpo.

## 8. QA — aceitação

- [ ] ≤2.500 tris medidos no GLB;
- [ ] indistinguível de função jogável em teste cego (não é Camponês, não é Miliciano);
- [ ] conversão visível por faixa+prop+gesto em screenshot lado a lado (antes/depois);
- [ ] `cough_recoil` legível junto ao gás sem careta (033);
- [ ] ícone 019 `trabalhador (alforje)` legível a 16 px;
- [ ] §13.5: nenhuma marca de submissão natural/escrária (revisão registrada) — o Súdito aparece como trabalhador, não como "servo por natureza".

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** custo de 30–40 instâncias skinned na 0.20.1 — se estourar, impostor distante (P2, síntese §2.1) entra; este modelo continua sendo o próximo.
- Súdito Propagandista e Miliciano são variantes P1 (bloco 120–131), não forks deste arquivo: compartilham corpo/faixa e trocam prop/clipes próprios.
