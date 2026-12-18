# 035 — Spike facial: morphs e expressões mínimas

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 035__spike-facial-morphs-expressoes |
| Asset (pt-BR) | Spike de morph targets faciais (expressões mínimas) |
| Categoria | fundação (spike) / personagem |
| Onda de criação | bloco 030–035 |
| Prioridade | P2 |
| Depende de (IDs) | 030 |
| Bloqueia (IDs) | — (gate opcional; MVP não usa facial completo) |
| Impacto no jogador | imersão (piscar/falar lidos de perto) — não bloqueia legibilidade |
| Esforço estimado | S — spike de 1 malha de cabeça + 1 cena; decisão go/no-go |
| Estado no repo hoje | ausente (cabeça procedural é esfera ico sem boca/olhos, `crates/cliente/src/main.rs:485-512`) |

## 1. Objetivo e papel no jogo

Decidir, com evidência, se expressões por *morph targets* (alvos de deformação de malha: formas alternativas posicionais) entram pós-MVP. A síntese (§2.2) já decide: **sem facial rig completo no MVP** — retratos são busto 3/4 (186) e ícones (019), não rosto animado em cena. Este spike só mede custo/triângulos e se o Bevy 0.20.1 anima pesos de morph em malha skinned. Se ausente para sempre, nada quebra: cabeça facetada sem feições é o estilo *greybox* atual.

## 2. Direção

Expressão mínima de trabalho, nunca caricatura: piscar, boca de fala genérica, boca de tosse (033). LOCKS: mesmos triângulos base da cabeça de 079; variação de feição nunca codifica função/etnia/gênero (§13.5). EXCLUDES: sem "rosto de herói", sem sorrisos de salvador, sem maquiagem/etnia como marcador.

## 3. Entregáveis (lista fechada)

- `spike_cabeca_morphs.glb` — cabeça RI-HUM-01 com 3 morphs nomeados ASCII: `morph_blink`, `morph_talk`, `morph_cough`;
- cena Bevy mínima alternando pesos 0→1 de cada morph (capturas no relatório do spike, fora deste diretório);
- nota de decisão (entra/não entra no pós-MVP) com custo em tris/bytes medido — **[NV]** até o run.

## 4. Especificações técnicas

- glTF: morph targets são diferenças posicionais por primitiva, com pesos na malha/nó **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.2.2 *Morph Targets*; §5.23 *mesh.weights*, §5.25 *node.weights* no sumário da spec).
- Blender: shape keys exportam como morph targets e podem ser animadas (peso) no mesmo clipe da cabeça **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html (*Shape Key Animations*; pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html ; fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html ).
- Bevy 0.20.1: suporte a pesos de morph em malha glTF skinned e interação com `AnimationPlayer` — **[NV]** (não localizado nos exemplos oficiais consultados de animação; spike decide). Exemplos oficiais cobertos: https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh.rs .

## 5. Caminho de produção

1. Esculpir 3 shape keys na cabeça de referência (030/079) no Blender; 2. exportar GLB com skin + morphs; 3. cena Bevy alternando pesos por teclado/tempo; 4. medir tris/bytes e registrar veredito. É descartável por desenho: se falhar, apaga-se o spike, não o elenco.

## 6. Licença e proveniência

Assets do spike: originais do projeto **[NV]** até linha no manifesto. Nenhuma fonte externa de rostos (Mixamo/Unity excluídos, síntese §§0.4/2.1; Quaternius só sob QAL **[NV jurídico]**) — rostos reais/famosos proibidos em qualquer hipótese.

## 7. Acessibilidade e localização

Expressões nunca são a única via de informação: fala tem legenda (síntese §5.2), tosse tem legenda `[gás lacrimogêneo — tossindo]`. Daltonismo irrelevante (forma, não cor).

## 8. QA — aceitação

- [ ] 3 morphs nomeados ASCII pesam 0→1 sem explosão de malha (captura antes/depois);
- [ ] custo medido em tris e bytes registrado (teto do GDD §14.1: personagem ≤10 mil triângulos — folga deve ser demonstrada);
- [ ] veredito escrito: adotar pós-MVP / descartar, com motivo;
- [ ] nenhum morph novo sem passar por este spike.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Bevy 0.20.1 pode não expor pesos de morph por código no pin — fallback documentado: expressões só em retrato 2D (186), cabeça 3D muda por troca de malha (sem morph).
- Risco de custo dobrar por cabeça em multidões (Súditos): se entrar, só para elenco próximo (jogadores), nunca para Súditos distantes.
