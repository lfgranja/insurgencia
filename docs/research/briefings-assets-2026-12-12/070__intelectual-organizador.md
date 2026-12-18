# 070 — Intelectual (Organizador): modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 070__intelectual-organizador |
| Asset (pt-BR) | Intelectual (Organizador) sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (função reconhecida a distância) + identidade |
| Esforço estimado | M — malha+roupa+2 props sobre o rig; clipes específicos em ciclo curto |
| Estado no repo hoje | ausente (nenhum modelo de função; avatar único procedural para todos) |

## 1. Objetivo e papel no jogo

Função de apoio/conversão (GDD §10.2): Q Discurso Inspirador (0,2 s, aura 8 m), W Propaganda (arremesso 0,5 s, 12 m/área 4 m), E Análise Materialista (0,3 s, 12 m), R Plano Mestre (canalização 3 s). O corpo precisa vender "organizar": gesticular para o grupo, arremessar papel, apontar/marcar e canalizar lendo o plano. Fallback sem o modelo: cone cinza + texto na HUD (perde-se a leitura de função em combate).

## 2. Direção

- **Silhueta:** vertical/esguia (síntese §2.2) — ombros estreitos, altura no topo da faixa 1,55–1,85 m; coluna reta, peso atrás (quem observa o grupo).
- **Roupa de trabalho:** camisa de tecido plano dessaturada + colete utilitário gasto com bolsos (não blazer formal, não "intelectual de terno"); calça de trabalho, botina comum. Cor de equipe só na faixa/peça geométrica (síntese §2.3), nunca na pele.
- **Ferramenta-assinatura:** prancheta com pilha de panfletos na mão não-dominante (`Tool_L`) + mapa enrolado nas costas (`Back`).
- LOCKS: prancheta/papel legíveis em silhueta; sem óculos como sinônimo de inteligência (evitar estereótipo §13.5); variação de corpo/rosto é camada ortogonal (120–131), nunca a função.
- EXCLUDES: sem aura/megafone mágico, sem marcas reais, sem texto legível no papel (texto borrado/ilustrativo — cartazes vivos são do bloco 178–189).

## 3. Entregáveis (lista fechada)

- `intelectual.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1, ver §4);
- props: `prancheta_panfletos.glb` (Tool_L), `mapa_enrolado.glb` (Back);
- clipes específicos (nomes ASCII): `speech_gesture` (Q), `leaflet_throw` (W, de 033), `point_mark` (E), `plan_channel` (R, loop de leitura 3 s);
- retrato/ícone: ícone de função em 019 (`prancheta c/ panfleto`, teste 16 px — síntese §2.6) e retrato busto 3/4 em 186 (P1 conforme síntese §2.2; ícone-vetor é P0).

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, props ≤800 tris cada, LOD1 ≤2.500 tris; teto GDD §14.1 personagem ≤10 mil tris; textura ≤2048².
- GLB Y-up/metros, ≤4 influências/vértice **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§§3.4, 3.7.3.3); sockets de 030 (`Tool_L`, `Back`); LOD por `VisibilityRange` manual do Bevy — API na 0.20.1 **[NV]** (síntese §13.2); fallback: troca de malha por distância no sistema local.
- Clipes: biblioteca comum (031) + `leaflet_throw` (033) + específicos acima; runtime `AnimationPlayer`/transições **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Premissas live: KayKit CC0 (tool animations p/ gestos base) **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; Kenney Mini Characters CC0 p/ diversidade corporal **[EV]** https://kenney.nl/assets/mini-characters .

## 5. Caminho de produção

1. Modelar corpo/roupa low-poly no Blender sobre o manequim de 030 (folha em 079); 2. props facetados separados nos sockets; 3. autorar/retargetar `speech_gesture`, `point_mark`, `plan_channel`; 4. LOD1 por decimação manual conferida (não automática cega); 5. validar no cliente minimizado com os 4 clipes + Propaganda. *Greybox*: silhueta+roupa flat sem textura; *final*: com material/textura do bloco 170–177.

## 6. Licença e proveniência

Modelo/props/clipes específicos: originais do projeto (manifesto, síntese §11) **[NV]** até autor/data/hash. Base de gestos, se retargetada de KayKit/Kenney: CC0 **[EV]** URLs em §4 — snapshot datado + hash por arquivo-fonte. Quaternius: não usar como base embarcada sem parecer **[NV jurídico]** (QAL **[EV]** https://quaternius.com/license.html ). Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Função lê-se por silhueta+ferramenta, não só por cor da faixa (daltonismo): prancheta+mapa tangíveis a 16 px no ícone (019) e a distância no modelo. Sem texto no asset; nome da função em pt-BR vive na HUD (019/UI), não na textura.

## 8. QA — aceitação

- [ ] tris dentro do orçamento (§4) medidos no GLB, não estimados;
- [ ] silhueta vertical distinguível das outras 5 funções em teste cego de screenshot (079/034);
- [ ] `plan_channel` segura 3 s sem deriva de papel/mapa (`Back` preso);
- [ ] `point_mark` aponta sem torção de ombro nas 3 escalas (034);
- [ ] ícone 019 legível a 16 px; retrato 186 usa mesma roupa/ferramenta;
- [ ] nenhum estereótipo §13.5: sem óculos-símbolo, sem gênero/etnia/religião atrelados à função (revisão registrada).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** *VisibilityRange* na 0.20.1 pinada para LOD automático — fallback troca manual por distância.
- Risco: prancheta confundir com escudo pequeno a distância — mitigar com pilha de papel branca no topo e teste em 034; se persistir, prancheta vai para `Belt_R` e a mão fica livre para `leaflet_throw`.
- Variante Corporação do Intelectual (P1, síntese §2.3) é geometria própria em 120–131, não recolor deste arquivo.
