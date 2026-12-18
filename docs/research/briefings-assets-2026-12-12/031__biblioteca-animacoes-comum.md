# 031 — Biblioteca de animações comum (retarget KayKit/Kenney)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 031__biblioteca-animacoes-comum |
| Asset (pt-BR) | Biblioteca comum de clipes ASCII sobre RI-HUM-01 |
| Categoria | personagem (animação) |
| Onda de criação | bloco 030–035 |
| Prioridade | P0 |
| Depende de (IDs) | 030 |
| Bloqueia (IDs) | 033, 034, 070–077 |
| Impacto no jogador | legibilidade de gameplay (idle/andando/coletando lidos em qualquer função) |
| Esforço estimado | L — curadoria, retarget e limpeza de ~14 clipes usados por todo o elenco |
| Estado no repo hoje | ausente — nenhum clipe no cliente; avatar procedural estático (`crates/cliente/src/main.rs:466-514`) |

## 1. Objetivo e papel no jogo

Clipes comuns a todas as funções/Súditos/guardas (síntese §2.1): locomoção e reação que o espelho local dispara a partir do estado do `Mundo` (mover, coletar, hit, queda). Sem eles, cada função (070–077) reinventaria andar/parar e o jogador não reconheceria estados (coletando vs. parado). Fallback: avatar deslizando sem animação (estado atual) — apenas para *greybox* de movimento.

## 2. Direção

Movimento de trabalho, não de desfile: passos curtos, ombros ocupados pela ferramenta. LOCKS: clipes *in-place* (raiz sem translação; posição é do `Mundo`); nomes ASCII estáveis abaixo; ciclo fechado nos loops. EXCLUDES: sem magia/gesto de "poder"; queda (`down`) sem gore/corpo (síntese §2.1); sem poses de salvador isolado (§13.5 — destaque é do grupo).

## 3. Entregáveis (lista fechada)

Arquivo único de biblioteca `anim_comum_ri_hum_01.glb` (ou clipes por arquivo §5/Python, um por linha):

- P0: `idle`, `walk`, `run`, `interact`, `tool_work`, `dig_work`, `chop_work`, `holding_tool`, `hit_react`, `down_no_gore`;
- P0/P1: `wave`, `sit`, `block_pose`, `crouch_walk`.

Cada clipe: nome ASCII exato acima, loop ou one-shot marcado no manifesto (síntese §11).

## 4. Especificações técnicas

- Runtime Bevy 0.20.1: `AnimationGraph::from_clip`/`from_clips`, `GltfAssetLabel::Animation(n)`, `player.play(index).repeat()`, transições com duração via `AnimationTransitions` **[EV]** https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh.rs e https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh_control.rs (transição de 250 ms no exemplo); API `AnimationPlayer` (play/stop/pausa/velocidade) **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Exportação Blender: modo *Actions* — cada ação em sua própria trilha NLA vira um clipe glTF **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html (pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html ; fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html ).
- Clipes-fonte: KayKit Character Animations declara 161 animações humanoides, separadas por `Rig_Medium`/`Rig_Large`, incluindo *tool animations* (digging, lockpicking, hammering, generic working) e movimento (walking, running, crawling, sneaking, crouching), arquivos FBX/GLTF **[EV]** https://kaylousberg.itch.io/kaykit-character-animations . Kenney Mini Characters: 40 assets animados **[EV]** https://kenney.nl/assets/mini-characters .

## 5. Caminho de produção

1. Baixar KayKit (CC0, ver §6) e Kenney Mini Characters; 2. retarget (remapear ossos) de `Rig_Medium` → RI-HUM-01 (030) no Blender, com limpeza de pés/raiz; 3. exportar biblioteca GLB (sem Draco/meshopt, síntese §0.3); 4. validar em cena Bevy (034). Kenney entra onde a diversidade corporal importa (acessórios/escala), sem mapear rótulos de gênero à função (síntese §2.1). *Greybox*: clipes KayKit crus no Bevy; *final*: retargetados/limpos.

## 6. Licença e proveniência

- KayKit Character Animations: CC0-1.0 declarado na página (free for personal/commercial, no attribution) **[EV]** https://kaylousberg.itch.io/kaykit-character-animations — snapshot datado + hash por arquivo no manifesto (síntese §11); versão gratuita (tier SOURCE pago não é necessário para usar os GLTF/FBX gratuitos **[EV]** mesma página).
- Kenney Mini Characters e demais Kenney: CC0, sem atribuição exigida **[EV]** https://kenney.nl/assets/mini-characters e https://kenney.nl/support .
- Mixamo/Unity Asset Store: **excluídos** como fonte de arquivo bruto — restrições incompatíveis com repo FOSS/forks **[EV síntese]** §§0.4, 2.1 da síntese; URL direta Adobe não verificada ao vivo nesta sessão **[NV]** — exclusão mantida por política, não por conveniência.
- Quaternius (animações): só sob QAL, jamais redistribuir como pacote de assets; uso incorporado exige parecer — **[NV jurídico]** (restrição de redistribuição **[EV]** https://quaternius.com/license.html ).

## 7. Acessibilidade e localização

Clipes são visuais: estados críticos também têm redundância não-animada (HUD/legenda, síntese §5.2). `down_no_gore` e `hit_react` devem ler-se em silhueta a distância (teste 034); nenhum clipe depende só de cor.

## 8. QA — aceitação

- [ ] Os 14 nomes ASCII existem, sem variação de grafia/caixa;
- [ ] loops (`idle`, `walk`, `run`, `tool_work`, `dig_work`, `chop_work`, `holding_tool`, `crouch_walk`) fecham sem salto de pose/pé;
- [ ] raiz sem translação em todos (posição vem do `Mundo`);
- [ ] retarget sem torção de ombro/quadril em `walk`/`run` (inspeção em escala nativa, 034);
- [ ] licença CC0 arquivada + hash por arquivo-fonte no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** qualidade do retarget `Rig_Medium`→RI-HUM-01 para `dig_work`/`chop_work` com ferramentas das funções — teste 034 é o gate; fallback: autorar esses dois à mão (033).
- **[NV]** inventário arquivo-a-arquivo dos zips KayKit/Kenney (tris/duração por clipe) — auditoria pós-download (síntese §13.4); nomes internos de arquivo podem divergir dos nomes ASCII finais.
- Kenney Mini Characters é pacote de personagens completos, não biblioteca de clipes separada: reusar clipes exige extração por ação no Blender — se a extração deformar a malha, Kenney fica só como referência de diversidade (034 decide).
