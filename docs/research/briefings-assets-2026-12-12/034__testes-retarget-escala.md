# 034 — Testes de retarget e escala (KayKit/Kenney → RI-HUM-01)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 034__testes-retarget-escala |
| Asset (pt-BR) | Matriz de testes de retarget, escala e sockets (gate de qualidade) |
| Categoria | fundação (QA de animação) |
| Onda de criação | bloco 030–035 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031 |
| Bloqueia (IDs) | 070–078 |
| Impacto no jogador | legibilidade de gameplay (clipe torto = função ilegível) + imersão |
| Esforço estimado | M — matriz executável + relatório com screenshots; sem asset novo final |
| Estado no repo hoje | ausente (nenhum glTF skinned importado no cliente ainda) |

## 1. Objetivo e papel no jogo

Gate mensurável entre fonte CC0 e elenco final: prova que clipes KayKit/Kenney (031) funcionam sobre RI-HUM-01 (030) nas escalas 1,55–1,85 m antes de modelar as funções (070–077). Sem este teste, retarget ruim só aparece depois das malhas — retrabalho em todo o bloco 070. Fallback: travar a biblioteca ao que passar; o resto volta para autoria manual (033).

## 2. Direção

Critério é o corpo em escala de jogo (câmera do cliente), não em viewport de modelador. LOCKS: mesmos clipes ASCII de 031; mesmas escalas de referência. EXCLUDES: nenhum ajuste cosmético de rosto/marca entra neste teste (§13.5: variação corporal é ortogonal à função — aqui só deformação/escala).

## 3. Entregáveis (lista fechada)

- cena de teste Bevy (câmara fixa, luz neutra) com manequim RI-HUM-01 executando os 14 clipes de 031;
- matriz de retarget KayKit `Rig_Medium` → RI-HUM-01: `idle, walk, run, interact, tool_work, dig_work, chop_work, holding_tool, hit_react, down_no_gore, wave, sit, block_pose, crouch_walk` (passa/falha por clipe);
- matriz Kenney Mini Characters → RI-HUM-01: mesmos 14 clipes quando extraíveis por ação;
- varredura de escala: 1,55 m / 1,70 m / 1,85 m × subconjunto `idle, walk, dig_work, cough_recoil` (033);
- relatório `relatorio-retarget-034.md` **fora** deste diretório de briefings (evidência, com screenshots) — este briefing só define o teste.

## 4. Especificações técnicas

- Cena montada com o padrão oficial: `WorldAssetRoot` + `AnimationPlayer` automático + `AnimationGraphHandle` **[EV]** https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh.rs ; troca de clipe por teclado no exemplo de controle **[EV]** https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh_control.rs .
- KayKit declara suporte a retarget por engines com *rig/skeletal retargeting*, avisando que animações foram feitas para os rigs KayKit e podem não ficar boas em outros **[EV]** https://kaylousberg.itch.io/kaykit-character-animations — é exatamente o risco medido aqui.
- Contrato de *skin* conferido no GLB final: ≤4 influências/vértice, pesos somam 1,0 **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); exportação Blender *Deformation Bones only* **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html (pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html , fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html ).
- Limiares numéricos de erro (deslizamento de pé, erro de socket em cm): **[proposta NV medição]** — o relatório fixa os limiares observados; não inventar precisão antes do primeiro run.

## 5. Caminho de produção

1. Importar KayKit `Rig_Medium` e Kenney no Blender; 2. aplicar retarget para os ossos de 030 (mapa de ossos no relatório); 3. exportar GLBs de teste; 4. rodar a cena no cliente minimizado (`--minimizado`, convenção do repo) capturando cada clipe nas 3 escalas; 5. classificar passa/falha e listar correções (limpar ombro, corrigir raiz) ou substituição por autoria (033). Ferramentas: Blender + Bevy 0.20.1 pinado.

## 6. Licença e proveniência

Só fontes CC0: KayKit CC0-1.0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; Kenney CC0 sem atribuição **[EV]** https://kenney.nl/assets/mini-characters e https://kenney.nl/support . Snapshots datados dos zips + hashes no manifesto (síntese §11) antes de qualquer cópia para `assets/`. Mixamo/Unity excluídos (síntese §§0.4, 2.1); Quaternius fora deste teste — **[NV jurídico]** sob QAL.

## 7. Acessibilidade e localização

O relatório inclui leitura em escala reduzida (60% da câmera de jogo) para garantir que `down_no_gore`/`hit_react`/`block_pose` se distinguem por silhueta, não só por detalhe — daltonismo não é afetado (sem informação só por cor).

## 8. QA — aceitação

- [ ] Matriz completa: 14 clipes × 2 fontes × (passa/falha + motivo);
- [ ] `walk`/`run` sem deslizamento de pé visível nas 3 escalas;
- [ ] socket `Tool_R` sem erro aparente em `dig_work`/`chop_work`/`holding_tool` com ferramenta-cubo de teste;
- [ ] nenhum vértice com >4 influências ou soma ≠ 1,0 no GLB retargetado;
- [ ] screenshots por clipe/escala arquivadas no relatório;
- [ ] decisão registrada: clipes reprovados vão para autoria (033) ou descarte.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Kenney Mini Characters são personagens completos (40 assets **[EV]** https://kenney.nl/assets/mini-characters ): extrair ação pode arrastar malha/escala própria — se a matriz Kenney falhar em massa, Kenney fica como referência de diversidade corporal para 120–131, não como fonte de clipes.
- **[NV]** `Rig_Large` do KayKit (menos animações, segundo a página **[EV]** mesma URL KayKit) não entra: RI-HUM-01 usa o mapa `Rig_Medium`; corpos largos são modelagem (070–075), não outro rig.
- Custo com 30–40 Súditos animados (GDD §14.1) não se mede aqui — só deformação; desempenho é dos spikes 003–007.
