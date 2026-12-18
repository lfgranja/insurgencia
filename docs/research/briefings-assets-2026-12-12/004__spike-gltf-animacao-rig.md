# 004 — Spike: importação glTF + animação/rig no Bevy 0.20.1 pinado

> Base: síntese §§0.3, 2.1, 11–13 + GDD §14.1/§14.2. Verificação web ao vivo em 12/12/2026, só primárias (docs.rs Bevy 0.20.1, Khronos): **[EV]** com URL; **[NV]** quando o fetch não confirmou.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 004__spike-gltf-animacao-rig |
| Asset (pt-BR) | Spike (*spike* = protótipo descartável de verificação técnica) de importação `.glb`, *skin* (deformação por esqueleto), `AnimationPlayer` e âncoras de rig `RI-HUM-01` — decide se o pipeline de personagens (030–035) é viável no pin `=0.20.1` |
| Categoria | fundação |
| Onda de criação | bloco 003–007 |
| Prioridade | P0 |
| Depende de (IDs) | 003 |
| Bloqueia (IDs) | 030, 031, 032, 033, 034, 035 (rig `RI-HUM-01`, biblioteca de animações, rig quadrúpede, clipes originais); indiretamente 070–079 (elenco) |
| Impacto no jogador | legibilidade de gameplay: sem animação esquelética não há leitura de canalização/interrompimento dos comandos do sim |
| Esforço estimado | M — 1 GLB skinned sintético + 3 clipes + matriz de extensões; vira L se retarget/LOD falhar e exigir workaround de engine |
| Estado no repo hoje | ausente: cliente 100% procedural, avatar facetado sem rig (síntese §0.2) **[EV local]** |

## 1. Objetivo e papel no jogo

Provar, **no binário pinado** (`bevy = "=0.20.1"`, features `3d`/`ui`, sem `default-features = false` **[EV local — `crates/cliente/Cargo.toml:8`]**), a cadeia inteira de personagens:

1. carregar cena GLB por `GltfAssetLabel` (cena/malha/textura/**animação**/skin);
2. tocar/blend clipes `in-place` (sem *root motion* — posição pertence ao `Mundo` do sim, síntese §2.1);
3. disparar evento de animação no frame de contato (`atacar_forte`, 2 m — síntese §4) e nos inícios de canalização;
4. rejeitar extensões não suportadas **antes** de modelar o elenco.

Decide a biblioteca mínima da síntese §2.1 (`idle, walk, run, interact, tool_work, dig/chop_work, holding_tool, hit, down` + originais `cough_recoil`, `stumble_back`, `collect_channel`…). Se o spike falhar, 030–035 nascem bloqueados por decisão errada — por isso ele precede o rig.

## 2. Direção (visual/sonora/de conteúdo)

O spike usa um boneco de teste propositalmente feio; a direção travada aqui é **técnica**, herdada da síntese §2.1:

- **LOCKS:** GLB único, Y-up, origem nos pés, escala normalizada 1,55–1,85 m; 21–25 ossos de deformação (`Hips→Spine→Spine1→Spine2→Neck/Head`, braços/pernas completos); ≤4 influências/vértice; sockets (*soquetes* = pontos de encaixe) `Tool_L/R, Back, Belt_L/R, Headwear`; nomes de osso/clipe ASCII estáveis.
- **LOCKS:** clipes in-place e sem root motion; posição/quantização (*quantization* = compressão com perda de precisão dos atributos) fora do arquivo.
- **EXCLUDES:** qualquer extensão da coluna ❌ do §4; morph target como substituto de malha separada para estados de prop (síntese §3); rig de pacote pronto mapeado por gênero/etnia à função (síntese §2.2).
- Silhueta/paleta finais são dos IDs 030+; este spike só fixa **forma de entrada**.

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | `tools/spike-gltf-*` (fora do pacote) | Projeto Blender mínimo do boneco de teste (não versiona no pacote — regra 003) |
| 2 | `boneco-teste.glb` + 3 clipes | `idle_teste`, `walk_teste`, `hit_teste` (evento de animação no contato) — descartável após o relatório |
| 3 | Cena Bevy de bancada (branch/exemplo temporário) | Carrega por `GltfAssetLabel::Scene(0)` e `::Animation(i)`; toca/blenda via `AnimationPlayer` |
| 4 | Matriz de extensões preenchida | Cada linha do §4 com veredito reproduzido em captura/log |
| 5 | Relatório do spike em `docs/research/` | Passos reproduzíveis, tempos de carga, tris medidos, divergências vs. docs “latest” |

Nenhum item entra em `assets/` do jogo: spike é evidência, não asset.

## 4. Especificações técnicas

Matriz de extensões Khronos no loader **0.20.1 pinado** — transcrição do suporte declarado (❌ = não suportado; ✅ = suportado):

| Extensão glTF | 0.20.1 | Consequência para o pipeline |
|---|---|---|
| `KHR_draco_mesh_compression` | ❌ | Sem Draco: malha vai crua no GLB |
| `EXT_meshopt_compression` | ❌ | Sem meshopt |
| `KHR_mesh_quantization` | ❌ | Sem quantização |
| `KHR_texture_basisu` | ❌* | \* formato KTX2 é suportado, **sintaxe da extensão não** (issue #19104 citada na fonte) |
| `EXT_texture_webp` | ❌* | Idem para WebP |
| `EXT_mesh_gpu_instancing` | ❌ | Sem instancing GPU via glTF (LOD/instância, se houver, é código) |
| `KHR_materials_variants` | ❌ | Sem variantes de material glTF; troca de estado = malha/material Bevy |
| `KHR_texture_transform` | ✅** | \*\* só em `base_color_texture` (issue #15310 citada na fonte) |

**[EV]** — https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ (seção *Supported KHR Extensions*).

| Tema | Regra | Evidência |
|---|---|---|
| Rótulos de carga | `GltfAssetLabel` tem variantes `Scene, Node, Mesh, Primitive, Texture, Material, DefaultMaterial, Animation, Skin, InverseBindMatrices`; `Animation(i)` resolve para `AnimationClip` | **[EV]** https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/enum.GltfAssetLabel.html |
| Reprodução/blend | `bevy_animation` 0.20.1 expõe `AnimationPlayer`, `AnimationClip`, grafo de blend (*animation graph* = grafo que mistura clipes), `advance_animations`/`animate_targets` | **[EV]** https://docs.rs/bevy_animation/0.20.1/bevy_animation/ |
| Evento de clipe | Trait `AnimationEvent` + macro derive disparam observer no frame do evento; API exata de registro na cena glTF = provar no spike | **[EV]** existência da trait — mesma URL acima; disparo a partir de clipe importado: **[NV]** até reproduzir |
| Validação prévia | glTF-Validator (Apache-2.0) valida contra glTF 2.0, relatório JSON, exit ≠ 0 com erro | **[EV]** https://github.com/KhronosGroup/glTF-Validator |
| Tetos | Personagem ≤10k tris (GDD §14.1) e alvo corpo+roupa 4.000–6.500 tris, LOD1 ≤2.500 (síntese §2.2) | **[EV local]** GDD §14.1; síntese §2.2 |
| Exportação Blender | Nomes de opções/checkboxes do exportador glTF 2.0 | **[NV]** — 3 URLs candidatas do manual retornaram 404 em 12/12/2026; não citar opção sem revalidar |

## 5. Caminho de produção

1. Modelar boneco mínimo (caixa+esferas) com `RI-HUM-01` reduzido (≥15 ossos basta ao spike) em Blender.
2. Exportar GLB “tudo desligado” (sem Draco/meshopt/quantização; PNG embutido) — **configuração exata [NV]** até revalidar o manual; registrar screenshots/marcos da caixa de diálogo no relatório.
3. Rodar glTF-Validator; arquivar relatório (exit 0 obrigatório).
4. Bancada Bevy **sem tocar o cliente de jogo**: carregar `Scene(0)`, listar clipes, tocar `idle→walk` com blend, disparar evento em `hit_teste`.
5. Teste negativo: GLB com `KHR_draco_mesh_compression` deve falhar de forma legível (ou ser rejeitado no QA do 003 antes de chegar à engine).
6. Medir: tempo de carga frio, tris por LOD, FPS em cena com 10+40 entidades (carga GDD §14.1: 10 jogadores, 30–40 Súditos, ≤20 PNJs/ilhas **[EV local]**).
7. Escrever relatório com veredito binário por pergunta do §8. Greybox aqui = o próprio boneco de teste; final continua sendo 030+.

## 6. Licença e proveniência (ação obrigatória)

- Boneco/clipes do spike: **originais do projeto** para teste; descartáveis, não entram no pacote nem no manifesto como `final`.
- Clipes futuros retargetados (biblioteca KayKit/Kenney): aquisição só com snapshot da licença do detentor + linha no manifesto (003 §6). Esta síntese registra KayKit Character + Tool Animations como CC0 **[EV síntese §2.1 — reconfirmar snapshot na aquisição, não nesta pesquisa]**.
- **Fora:** Mixamo/Unity Asset Store como fonte de arquivo bruto; Quaternius sob QAL como pacote público (uso incorporado ≠ redistribuição de GLB — síntese §0.4).
- Pendência **[NV]**: nomes internos de zip/pacote e licença por kit só se confirmam no download individual (síntese §13.4); nada deste spike autoriza copiar modelo de pacote real.

## 7. Acessibilidade e localização

- Nomes de clipe/ossos em ASCII (contrato técnico); rótulos pt-BR glossados ficam no material de produção (030+), não no GLB.
- Evento de animação de impacto nunca é a única leitura do golpe: contato exige redundância visual/sistêmica (síntese §4: recuo+poeira/lascas). Quem não vê a animação (modo reduzir movimento) ainda recebe o resultado do sim.
- Alternância de animação por cor está proibida: estado lê-se por forma/movimento ( Locke do §2; daltonismo-safe, síntese §3.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLB de teste carrega via `GltfAssetLabel::Scene(0)` e `::Animation(i)` no pin `=0.20.1` sem erro **[EV API]** — URLs do §4.
- [ ] `idle→walk` com blend visível, sem salto de raiz (in-place), pés sem deslize grosseiro em captura de referência.
- [ ] Evento de `hit_teste` dispara no frame do contato (log com contador de frames; tolerância declarada no relatório).
- [ ] Cada extensão ❌ do §4 reproduzida: arquivo com a extensão é rejeitado pelo QA (003) — matriz assinada no relatório.
- [ ] glTF-Validator exit 0 + relatório arquivado **[EV]** — https://github.com/KhronosGroup/glTF-Validator.
- [ ] Tris medidos ≤ tetos (personagem ≤10k GDD §14.1 **[EV local]**); tempo de carga registrado (valor vira baseline dos 030+).
- [ ] Nenhum arquivo do spike em `assets/` do pacote (checagem por `git status`/listagem).

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Fallback |
|---|---|
| Opções exatas de exportação do Blender divergem do manual **[NV]** | Relatório fotografa a caixa de diálogo real instalada; pipeline cita a versão do Blender usada |
| `VisibilityRange`/LOD em cena glTF na 0.20.1 (síntese §13.2) **[NV]** | LOD manual por troca de `WorldAssetRoot`/malha se a API não cobrir cena importada |
| Eventos de clipe só via código, não de dentro do GLB **[NV]** | Tabela clipe→frame→evento em código do cliente (030+) |
| Retarget KayKit→`RI-HUM-01` distorce deformação | Clipes originais obrigatórios da síntese §2.1; spike mede a distorção@idle/walk antes de aprovar a biblioteca |
| Docs “latest” divergem do pin (síntese §12.1) | Toda afirmação deste briefing cita URL com `0.20.1`; “latest” é **[NV]** por definição |
