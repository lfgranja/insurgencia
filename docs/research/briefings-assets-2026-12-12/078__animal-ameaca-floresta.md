# 078 — Animal-ameaça da floresta (sobre RI-QUA-01)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 078__animal-ameaca-floresta |
| Asset (pt-BR) | Animal-ameaça da floresta (quadrúpede P0/P1) |
| Categoria | personagem (animal) |
| Onda de criação | bloco 070–079 |
| Prioridade | P1 |
| Depende de (IDs) | 032 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | imersão + legibilidade (perigo territorial do Aqueduto lido antes do dano) |
| Esforço estimado | M — malha original low-poly + 4 clipes; espécie travada aqui |
| Estado no repo hoje | ausente (nenhum animal no cliente; floresta é só árvores/rochas procedurais) |

## 1. Objetivo e papel no jogo

Ameaça territorial da Rota Superior/Aqueduto (síntese §2.5): investe (`run_charge`) e fuça o solo (`root_ground`) no entorno da bomba/filtro/roda (GDD: desafio do Aqueduto). Sem o animal, a floresta é cenário morto e o perigo invisível até o dano. Fallback *greybox* P0: bloco escuro com patrulha textual (sem corpo) enquanto 032 não fecha — por isso P1 no final, com substituto provisório.

## 2. Direção

- **Espécie [HIPÓTESE]:** porco-do-mato genérico (queixada/porco-montês como referência de proporções, **sem** nome científico no asset e sem reivindicar espécie canônica — o GDD não nomeia, síntese §2.5).
- **Silhueta:** ombros altos, cabeça baixa e focinho largo (`Muzzle` de 032), pernas curtas fortes, cauda curta; pelo/couro em facetas marrons dessaturadas com faixa mais clara no dorso (leitura a distância).
- **Comportamento visual:** territorial, não predador de cinema — fareja, fuça, investe curto e desvia. 
- LOCKS: massa de ombro como leitura nº 1; focinho sempre o ponto mais baixo da cabeça.
- EXCLUDES: sem presas de fantasia, sem olhos vermelhos brilho, sem gore em morte/fuga (§13.5/síntese §2.5: morte = fuga/despawn/fade); sem tratar animal nativo como "praga" — ele defende território, não é monstro.

## 3. Entregáveis (lista fechada)

- `animal_ameaca_floresta.glb` — corpo sobre RI-QUA-01 (LOD0; LOD1 = perfil simplificado);
- clipes ASCII próprios: `idle_sniff` (farejar, loop), `walk_quad`, `run_charge` (investida em linha), `root_ground` (fuçar o solo de focinho), `flee_despawn` (fuga + fade do sistema de VFX; clipe é só a corrida de saída);
- retrato/ícone: **sem** retrato (186 não cobre fauna); ícone só se entrar em bestiário futuro — **[NV]** necessidade; folha de modelo em 079 é a referência visual.

## 4. Especificações técnicas

- Orçamento (síntese §2.5): original low-poly 800–2.500 tris (corpo), meta 1.800; LOD1 ≤1.000 (proposta). Preferir original a fontes sob QAL/CC-BY por modelo **[NV jurídico]** (síntese §2.5).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); rig 032.
- Clipes: autoria sobre RI-QUA-01 (sem retarget humanoide — síntese §2.5); exportação por ações NLA **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html ; runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Fade de saída: material/transparência do bloco 055–066 — **[NV]** API exata na 0.20.1 pinada (síntese §13.2).

## 5. Caminho de produção

1. Travar proporções na folha 079 (frente/perfil/costas) como porco-do-mato genérico; 2. modelar facetado sobre 032 no Blender; 3. autorar os 5 clipes (marcha quadripedal simples por ciclo de pernas); 4. validar `root_ground` junto à bomba do Aqueduto (ambiente 080–086) sem atravessar o solo. *Greybox*: volume marrom com `walk_quad`; *final*: malha+clipes completos.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11): autor/data/hash + confirmação de que nenhuma malha externa foi incorporada. Referências (foto de porco-montês, modelos sob QAL/CC-BY) são só estudo — uso embarcado exigiria licença por modelo verificada **[NV jurídico]** (síntese §§2.5, 13.6); Quaternius fauna sob QAL veda redistribuição como pacote **[EV]** https://quaternius.com/license.html . Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Perigo lê-se por silhueta (ombro alto/focinho baixo) + investida, não por cor de pelo; sem texto/ícone obrigatório. Faixa dorsal clara é redundância, nunca canal único (daltonismo).

## 8. QA — aceitação

- [ ] 800–2.500 tris medidos; LOD1 ≤1.000;
- [ ] teste cego: lê-se "animal territorial de floresta" (não monstro, não mascote) em screenshot;
- [ ] `root_ground` com focinho tocando o plano sem interpenetrar em declive leve;
- [ ] `run_charge` em linha reta sem torção de pernas nas 2 escalas de corpo aprovadas em 079;
- [ ] zero gore/correspondência com espécie real nomeada no arquivo (nenhum metadado de espécie);
- [ ] validador limpo; ≤4 influências/vértice.

## 9. Riscos, alternativas e pendências [NV]

- **[HIPÓTESE]** espécie e proporções são proposta (GDD não nomeia): se a direção trocar a espécie, o rig 032 sobrevive (reescala/pesos novos), esta malha não.
- **[NV]** marcha quadripedal convincente sem biblioteca CC0 verificada: ciclo simples de 4 tempos é o alvo; IC de pés fica fora (engine).
- Veado/capivara/ave (P1/P2, síntese §2.5) são fauna de ambiente do bloco 120–131 sobre o mesmo rig — não reutilizar esta silhueta.
