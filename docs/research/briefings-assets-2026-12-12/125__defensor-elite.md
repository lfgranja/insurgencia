# 125 — Defensor de Elite (guarda reforçado)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 125__defensor-elite |
| Asset (pt-BR) | Defensor de Elite (silhueta ampliada, blindagem genérica) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações), 120 (variantes padronizadas Corporação — base de blindagem) |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade de gameplay (ameaça graduada: comum × elite) |
| Esforço estimado | L — silhueta ampliada exige retopo+reescala sobre RI-HUM-01 e clipes próprios |
| Estado no repo hoje | ausente (defensores de elite só como regra no GDD §10.4 — [EV local]) |

## 1. Objetivo e papel no jogo

Defensor de elite da ilha: o Agitador confunde defensores comuns por 4 s, mas **elite resiste à metade (2 s)** (GDD §10.4 E [HIPÓTESE], critério de aceite). O Plano Mestre do Intelectual enfraquece NPCs da ilha em −10% por aplicação (§10.2 R). O jogador precisa reconhecer "este aqui não cai no rumor" antes de gastar a habilidade — por silhueta, não por HP bar. Fallback greybox: Policial (123) escalado 1,1× com faixa reforçada, marcado como provisório.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta ampliada sobre RI-HUM-01 (síntese §2.4): ombros largos, blindagem de placas lisas genéricas sobre uniforme funcional padronizado família Corporação (120) — **sem insígnia, brasão ou cor de unidade real** **[NV revisão de marcas]**, sem elmo medieval/fantástico (materialismo, Pilar II). Escudo compósito liso maior que o do Guerreiro Comuna. LOCKS: mesma rede RI-HUM-01 (reescalonada), paleta sóbria pesada. EXCLUDES: aura/poder de "escolhido" (GDD §13.5 — elite é posição material, não essência), marca real, estereótipo de violência natural, magia.

## 3. Entregáveis (lista fechada)

- Corpo+blindagem do Defensor de Elite (RI-HUM-01 ampliado) — LOD0 ≤8.000 tris / LOD1 ≤3.000
- Placas de blindagem lisas genéricas (conjunto de props separadas por socket: peito, ombros, canelas)
- Escudo compósito liso reforçado (prop separada, socket `Tool_L`) — ≤800 tris
- Faixa geométrica de elite (peça física larga, família 120 — nunca brilho/aura)
- Clipe original `heavy_bash` (batida pesada com escudo, in-place)
- Clipe original `resist_rumor_recoil` (sacudida curta e retoma guarda — legível como "resistiu")
- Clipe `guard_idle` reaproveitado de 122 com offset de peso (reescala de amplitude, registrar no manifesto)
- Clipe `patrol_walk` lento reaproveitado de 031 (retarget com amplitude reduzida)

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Teto ≤8.000 tris (síntese §2.4), abaixo do teto GDD §14.1 de 10.000; textura ≤2048².
- Reescala sobre RI-HUM-01: altura final dentro/fora da faixa 1,55–1,85 m **[NV]** — registrar a escala exata no manifesto e validar colisão/camera no spike 003; proporções não podem quebrar sockets de 120/123.

## 5. Caminho de produção

1. Original no Blender: partir do corpo padronizado do 120 (Corporação) e modelar blindagem/silhueta ampliada como geometria própria — não é escala uniforme do Policial.
2. Clipes comuns retargetados da KayKit Character Animations (CC0, inclui sets de combate/blocking [EV] — https://kaylousberg.itch.io/kaykit-character-animations ); `heavy_bash`/`resist_rumor_recoil` originais (síntese §2.1: clipes de reação são originais obrigatórios).
3. Blindagem lisa genérica: referência de leitura apenas em Kenney Blocky Characters (CC0 [EV] — https://kenney.nl/assets/blocky-characters ); nenhum prop Kenney embarcado sem geometria refeita.
4. Greybox provisório: Policial do 123 escalado, assinalado no manifesto.

## 6. Licença e proveniência (ação obrigatória)

- Modelo/clipes originais: cessão FOSS do projeto (manifesto §11).
- KayKit (clipes retargetados): CC0-1.0 [EV URL do §5]; snapshot datado em `LICENSES/`; não redistribuir o zip-fonte.
- **[NV]** revisão de marcas por asset: blindagem/faixa/uniforme sem referência a unidade/força/fabricante real — checklist visual arquivado.
- QAL/Quaternius **não** usar como base deste corpo (síntese §0.4: QAL não redistribui GLB em pacote público) **[NV jurídico por kit]**.

## 7. Acessibilidade e localização

- Elite legível por silhueta ampliada + faixa larga física, nunca só cor (daltonismo).
- Ícone de guarda (síntese §2.6) com variante "elite" por forma (placa a mais), forma+número, escala 200%.
- Sem texto no modelo; estado "resistiu ao rumor" também sinalizado por gesto (`resist_rumor_recoil`) + HUD pt-BR.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ≤8.000 tris LOD0; glTF-Validator limpo.
- [ ] Reconhecimento a 25 m (alcance de ilha, GDD §10.1): silhueta ampliada distinguível do Policial (123) e do Guerreiro em escala de cinza.
- [ ] `resist_rumor_recoil` lê-se como recusa do efeito sem texto (teste com captura lado a lado comum×elite).
- [ ] Colisão/câmera validadas na escala ampliada (spike 003 registrado).
- [ ] Nenhuma marca real; manifesto atualizado.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** reescala sobre RI-HUM-01 pode quebrar retargets de 031 e sockets — validar pesos antes do passe de blindagem.
- **[NV]** escala final (acima de 1,85 m?) é decisão de design pendente — não canonizar sem registro no GDD; até lá, faixa 1,85 m máx. é a hipótese de trabalho **[HIPÓTESE-DESIGN]**.
- Alternativa: elite = Policial (123) com blindagem modelada e escala 1,1×, se o retopo completo estourar o esforço L.
