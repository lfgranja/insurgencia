# 032 — Rig quadrúpede RI-QUA-01

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 032__rig-quadrupede |
| Asset (pt-BR) | Rig quadrúpede de deformação (animal-ameaça e fauna) |
| Categoria | personagem (fundação) |
| Onda de criação | bloco 030–035 |
| Prioridade | P0 |
| Depende de (IDs) | 003 (convenção GLB/pipeline e spike de importação) |
| Bloqueia (IDs) | 078, 079 |
| Impacto no jogador | imersão + legibilidade (ameaça da floresta lê-se como animal, não como humanoide) |
| Esforço estimado | M — esqueleto próprio + *skin* de referência; sem retarget humanoide |
| Estado no repo hoje | ausente (nenhum animal no cliente; só árvores/rochas procedurais) |

## 1. Objetivo e papel no jogo

Esqueleto quadrúpede para o animal-ameaça da floresta (078; espécie é **[HIPÓTESE]**, GDD não nomeia — síntese §2.5) e fauna ambiente futura do bloco 120–131. Sem rig próprio, a tentação é deformar RI-HUM-01 (030) — quebra de proporções e de leitura. Fallback: animal como bloco estático deslizando (só *greybox* de rota do Aqueduto).

## 2. Direção

Silhueta animal compacta e pesada (ombros altos, cabeça baixa): o perigo lê-se pela massa e pela investida, não por feição. LOCKS: 4 pernas independentes (sem *driver* que trave marcha), mandíbula e cauda como deformação secundária legível. EXCLUDES: sem gore/morte encenada (síntese §2.5: morte = fuga/despawn/fade); sem antropomorfismo (nada de ombros humanoides).

## 3. Entregáveis (lista fechada)

- `ri_qua_01_ref.glb` — malha quadrúpede de referência com *skin* (volume simples, só validação);
- hierarquia (18–22 ossos de deformação), nomes ASCII: `Root, Hips, Spine, Spine1, Neck, Head, Jaw, Tail1, Tail2, Ear_L, Ear_R` + por perna `UpperLeg, LowerLeg, Foot` ×4 (`_FL, _FR, _BL, _BR`);
- sockets: `Muzzle` (em `Head`, ponto de focinho/contato), `Back` (em `Spine1`, para volume/vegetação aderida);
- folha do rig em 079.

## 4. Especificações técnicas

- Mesmo contrato glTF de 030: GLB sem Draco/meshopt, Y-up, metros **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.4); *skin* com ≤4 influências/vértice `JOINTS_0`/`WEIGHTS_0` `VEC4` **[EV]** (§3.7.3.3).
- Exportação: *Deformation Bones only*, *Bone influences* = 4 **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html (pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html ; fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html ).
- Runtime: mesma cena skinned glTF/`AnimationPlayer` do humanoide **[EV]** https://docs.rs/crate/bevy/latest/source/examples/gltf/gltf_skinned_mesh.rs — nenhuma API nova; **[NV]** custo de N animais simultâneos (carga GDD §14.1).

## 5. Caminho de produção

1. Armature quadrúpede no Blender (autoria original, GPL) com rig de controle separado; 2. *skin* na malha de referência (volumes por primitiva facetada, coerente com a direção low-poly); 3. exportar `ri_qua_01_ref.glb`; 4. clipes próprios entram em 078 (marchas não vêm de KayKit humanoide). Referência visual externa (fotos/modelos): só estudo, Quaternius sob QAL — ver §6.

## 6. Licença e proveniência

Rig e malha de referência: originais do projeto (licença interna FOSS, manifesto síntese §11) **[NV]** até linha com autor/data/hash. Quaternius fauna/animação: **só sob QAL** e com parecer — **[NV jurídico]**; QAL veda redistribuir os GLBs como pacote de assets, permitindo incorporar a produto compilado **[EV]** https://quaternius.com/license.html — para repo FOSS modular isso é incompatível sem decisão escrita. Mixamo/Unity: excluídos (síntese §§0.4, 2.1) **[EV síntese]**.

## 7. Acessibilidade e localização

Sem texto no asset. Leitura de ameaça não depende só de cor: silhueta + movimento (078) distinguem animal-ameaça de fauna ambiente em daltonismo.

## 8. QA — aceitação

- [ ] 18–22 ossos de deformação nomeados ASCII; pernas `FL/FR/BL/BR` independentes;
- [ ] ≤4 influências/vértice, pesos normalizados;
- [ ] *skin* não colapsa em `run_charge`/`root_ground` de 078 (inspeção no cliente);
- [ ] origem no centro sob o corpo, pés no plano Y=0 em repouso;
- [ ] validador Khronos limpo; zero extensão fora da *allowlist* (síntese §11.2).

## 9. Riscos, alternativas e pendências [NV]

- **[HIPÓTESE]** espécie/proporções do animal (GDD não nomeia; síntese §2.5 sugere porco-do-mato genérico) — 078 trava a silhueta; o rig aceita reescala por raiz.
- **[NV]** marcha quadripedal crível sem biblioteca CC0 verificada: clipes nascem em 078; se `run_charge` exigir IK de pés no chão, isso é sistema de engine, não do rig — fora do escopo.
