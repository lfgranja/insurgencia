# 030 — Rig RI-HUM-01 (esqueleto humanoide canônico)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 030__rig-ri-hum-01 |
| Asset (pt-BR) | Rig RI-HUM-01 — esqueleto humanoide único de deformação |
| Categoria | personagem (fundação) |
| Onda de criação | bloco 030–035 |
| Prioridade | P0 |
| Depende de (IDs) | 003 (pipeline/manifesto e spike de importação glTF) |
| Bloqueia (IDs) | 031, 033, 034, 035, 070–077, 079 |
| Impacto no jogador | legibilidade de gameplay (todas as funções leem do mesmo esqueleto) + identidade |
| Esforço estimado | L — esqueleto + *skin* (ligação malha–ossos) de referência + sockets, validados em engine |
| Estado no repo hoje | ausente — avatar atual é procedural sem rig: `criar_avatar` em `crates/cliente/src/main.rs:466-514` (base cilíndrica + cone de corpo + esfera ico de cabeça, sem membros) |

## 1. Objetivo e papel no jogo

Esqueleto único para 6 funções (070–075), Súdito-trabalhador (076) e guardas (077): comandos de movimento/ação do `Mundo` (posição autoritativa) só movem a raiz; o corpo anima por clipes *in-place* (sem deslocamento na raiz). Sem este rig, cada função exigiria esqueleto próprio e retarget (transferência de animação entre esqueletos) por modelo — custo triplicado e inconsistência visual. Fallback se ausente: manter o cone/esfera procedural atual (zero leitura de função/ferramenta).

## 2. Direção

Silhueta neutra de referência (T-pose de autoria, não pose jogável): proporções para normalização 1,55–1,85 m (síntese §2.1). LOCKS: nomes de ossos/sockets em ASCII estáveis (contrato com 031/033/034); origem nos pés; escala aplicada na raiz do personagem, nunca na malha. EXCLUDES: sem ossos faciais/dedos no MVP (síntese §2.2: sem facial rig completo); sem marcas reais; variação corporal é camada de modelo (070–079/120–131), nunca do esqueleto — §13.5: função define o papel, não etnia/gênero/religião.

## 3. Entregáveis (lista fechada)

- `ri_hum_01_ref.glb` — malha de referência facetada (mannequin) com *skin*, só para validar deformação;
- hierarquia de deformação (21 ossos): `Root, Hips, Spine, Spine1, Spine2, Neck, Head, Clavicle_L/R, UpperArm_L/R, ForeArm_L/R, Hand_L/R, UpperLeg_L/R, LowerLeg_L/R, Foot_L/R, Toe_L/R`;
- sockets (nós vazios filhos de junta, não-deformantes): `Tool_L, Tool_R` (em `Hand_L/R`), `Back` (em `Spine2`), `Belt_L, Belt_R` (em `Hips`), `Headwear` (em `Head`);
- folha de rig em 079 (turnaround do manequim com nomes/origens marcados, texto só na folha de autoria).

## 4. Especificações técnicas

- Formato: GLB glTF 2.0 sem Draco/meshopt/quantização/extensões de textura (síntese §0.3); Y-up, metros, origem nos pés **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.4: +Y up, unidades em metros).
- *Skinning*: até 4 influências/vértice, pesos somam 1,0 — `JOINTS_0`/`WEIGHTS_0` em `VEC4` **[EV]** mesma URL (§3.7.3.3: limite de 4 juntas por conjunto; soma renormalizada após quantização); matrizes de ligação inversa `MAT4` **[EV]** (§3.7.3.1). Espada/ferramenta presas à mão como subgrafo de nó-junta é o padrão previsto **[EV]** (§3.7.3.2) — base dos sockets.
- Exportação Blender: "Export Deformation Bones only" (controle/IK ficam fora; animação de deformação é assada/baked) e *Bone influences* = 4 **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html ; idem em pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html e fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html .
- Runtime Bevy 0.20.1: cena glTF gera `SkinnedMesh` + `AnimationPlayer` automático **[EV]** https://docs.rs/crate/bevy/latest/source/examples/gltf/gltf_skinned_mesh.rs ; limites de juntas do *skin* no loader: **[NV]** spike 003.

## 5. Caminho de produção

1. Autorar armature no Blender (GPL) com os 21 ossos de deformação + rig de controle separado (não exportado); 2. pintar pesos no manequim com *Limit Total* = 4 + *Normalize All* **[EV]** manual Blender acima; 3. exportar cópia com *Deformation Bones only*, `+Y Up`, transforms aplicados; 4. importar no Bevy 0.20.1 e conferir juntas via exemplo oficial. Greybox vs. final: o manequim é ferramenta de validação, nunca asset final.

## 6. Licença e proveniência

Original (autoria do projeto, cessão FOSS registrada no manifesto da síntese §11): CC0-equivalente interno do repo **[NV]** até a linha no manifesto com autor/data/hash. Fontes de referência de animação (KayKit/Kenney, §5 de 031) não entram neste arquivo. Quaternius: apenas estudo visual sob QAL, nunca embarcar malha — **[NV jurídico]** sobre redistribuição em pacote FOSS público (QAL veda redistribuir os assets como assets **[EV]** https://quaternius.com/license.html ). Mixamo/Unity: excluídos como fonte de arquivo bruto (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Nenhum texto no asset (nomes são ASCII de engine, não localizados). Acessibilidade entra pelos clipes (031: silhueta legível a 200% de escala de UI não se aplica ao rig; leitura corporal a distância é QA de 034).

## 8. QA — aceitação

- [ ] glTF-Validator sem erros; *allowlist* de extensões limpa (síntese §11.2);
- [ ] exatamente os 21 ossos de deformação nomeados, nenhum osso de controle exportado;
- [ ] ≤4 influências/vértice, soma de pesos = 1,0 (tolerância do validador Khronos **[EV]** §3.7.3.3);
- [ ] escala 1,55/1,70/1,85 m sem deformação de *skin* visível no cliente minimizado;
- [ ] sockets `Tool_L/R` alinhados à mão em pose de ferramenta (teste 034).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** limite de juntas/peso do loader Bevy 0.20.1 e custo por personagem com 40 Súditos (GDD §14.1) — spike 003 decide; fallback: LOD1 com menos influências.
- Divergência de âncora da síntese §0.1 (branch atual × `origin/dev`) não afeta o rig, mas trava constantes de alcance dos clipes — reconciliar antes de casar animações a números.
