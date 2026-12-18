# 101 — Família de Máquinas da Greve (máquina + esteira + painel/válvula)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 101__maquinas-greve-familia |
| Asset (pt-BR) | Maquinário da Greve: máquina sabotável, esteira transportadora, painel de comando e válvula |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 003–007 (pipeline/manifesto/QA, spike de VFX partículas) · bloco 055–066 (VFX sabotagem/vapor, quando existir) |
| Bloqueia (IDs) | tarefa conjunta "Sabotar Maquinário" (8 s) e Sabotagem Estrutural do Artesão (R, 4 s) na Greve (GDD §8.3/§10.3) |
| Impacto no jogador | legibilidade de gameplay (estado da máquina lido por correia/vibração/fumaça, não só por cor) |
| Esforço estimado | L — máquina hero com correia animada + 3 estados + 3 subentregáveis articulados |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Na Ilha Industrial — A Greve (GDD §8.3/§8.5), três ações simultâneas vencem o desafio:
Artesão Sabotar Maquinário (tarefa de 8 s), Guerreiro Defender Barricada (10 s) e
Intelectual Negocia (3 perguntas). A máquina é o alvo físico da sabotagem: o Artesão
(R — Sabotagem Estrutural, GDD §10.3: canalização 4 s, 600 de dano, 8 s de inatividade,
+25% se marcada **[HIPÓTESE]**) e a tarefa conjunta de 8 s mexem neste asset.
Estados (síntese §3.2): operando (correia animada, vapor, vibração) / sendo sabotada
(faíscas+fumaça+correia solta) / parada (óleo+parada). Se ausente: greybox = bloco
metálico + cilindro; o jogador não lê "sabotando agora" nem "máquina parada".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: motor industrial de chapa rebitada sobre base, volante lateral grande,
correia aberta para a esteira, chaminé curta; painel de comando separado com
manômetro e 2 alavancas; válvula de roda em tubo lateral. Paleta Corporação fria/
ordenada/serial (chapa grafite, ferrugem contida no sabotando) — síntese §8.
Materiais: metal fosco, correia de couro escura, óleo brilhante no estado parada.
LOCKS: mesma silhueta nos 3 estados (só correia/posições/vapor mudam); pivôs fixos;
sem brilho emissivo mágico. EXCLUDES: engrenagem fantástica/energia, texto em IA/marca
real/logo, vapor como fumaça mágica colorida (vapor branco-cinzento físico **[EV — síntese §4]**),
referência a artista vivo.

## 3. Entregáveis (lista fechada)

**A. Máquina principal (3 estados, malhas separadas)**
1. `maquina_greve_operando.glb` — correia tensa, volante girando (clipe ou rotação por código **[NV]**), vibração ±2 mm (procedural), vapor no bocal.
2. `maquina_greve_sabotando.glb` — correia solta/caída de um lado, painel/chapa com marcas de impacto, poça de óleo incipiente.
3. `maquina_greve_parada.glb` — correia frouxa no chão, volante parado desalinhado, mancha de óleo sob a base.

**B. Subentregáveis enumerados**
4. `esteira_transportadora.glb` — rolos + cinta, carga móvel (caixas) sobe posição por distância; pivôs `rolo_N`.
5. `painel_comando.glb` — caixa de comando com manômetro (agulha por rotação), 2 alavancas com pivô (`alavanca_1`, `alavanca_2`), 2 lâmpadas físicas.
6. `valvula_maquina.glb` — volante de válvula com pivô `eixo_valvula` (gira no sabotando), tubo e flange.
7. `correia_solta.glb` — correia destacada reutilizável (estado sabotando/parada), sem animação própria.
8. `maquina_greve_colisao.glb` — proxies (base 3,0 × 1,8 m; esteira; painel), fora do pacote final se o cliente usar colliders de código.

VFX associados (não são este asset, apenas gatilhos nomeados p/ bloco 055–066):
`vfx_faiscas_sabotagem`, `vfx_vapor_bocal`, `vfx_fumaca_sabotagem` (síntese §4: faíscas balísticas+fumaça+óleo).

## 4. Especificações técnicas

- Formato: `.glb` único por peça, Y-up, origem na base, sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- Orçamento: máquina ≤2.000 tris (máquina, síntese §3); esteira ≤800; painel ≤500; válvula ≤400 **[EV — síntese §3 convenções]**.
- Dimensões de trabalho **[NV]** (proposta de arte, não canon GDD): máquina ≈3,0 × 2,2 × 1,8 m; esteira segmento 2,0 m repetível; painel 0,9 × 1,4 m; válvula Ø0,45 m.
- Pivôs ASCII estáveis: `volante`, `correia`, `eixo_valvula`, `alavanca_1/2`, `ponteira_manometro`, `rolo_N`.
- Animação: rotação procedural por código (volante/rolos/válvula) — clipe glTF de rotação **[NV]** até spike Bevy 0.20.1 de eventos de clipe (síntese §13).
- Textura PNG autoria ≤1024² embutida (chapa/ferrugem), ≤2048² teto do pacote **[EV — síntese §11]**.

## 5. Caminho de produção

1. Base de referência CC0: Kenney Factory Kit — 140 assets, tags *conveyor/belt/industrial/warehouse/factory*, CC0, v3.0 (01/05/2026) **[EV — https://kenney.nl/assets/factory-kit]**; página de suporte confirma CC0 sem atribuição obrigatória **[EV — https://kenney.nl/support]**.
2. Síntese manda: **original sobre base Kenney Industrial** (síntese §§1.3/3.2). Modelar máquina/esteira/painel/válvula originais em Blender reusando linguagem (proporção/cor) do kit, **sem** embarcar GLB do kit sem auditoria.
3. Nomes internos/conteúdo do zip Kenney (quais modelos de esteira/máquina existem, tris por arquivo) **[NV]** até download + `catalogo`/inventário arquivo a arquivo (síntese §13.4).
4. Greybox: primitivas no cliente; final: 8 GLBs acima, validados em engine.

## 6. Licença e proveniência (ação obrigatória)

Originais do projeto → registrar cessão/licença própria no manifesto. Se peça Kenney
entrar no pacote: CC0-1.0 **[EV — https://kenney.nl/assets/factory-kit]**, snapshot
datado da licença em `LICENSES/`, linha no manifesto com todos os campos da síntese §11
(`id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256,
bytes, restricoes, tecnico{triangulos, textura_max, alpha, loudness},
verificacao{glTF-Validator, raster-QA, em-engine, aprovado_por}`). QAL/BY-SA/NC/ND = fora.

## 7. Acessibilidade e localização

Estado lido por forma+movimento: correia tensa×solta×no chão, volante girando×parado,
fumaça/faíscas só no sabotando; nunca só por cor de lâmpada. Manômetro tem marca
geométrica (seta+arco) além da cor. Legenda sonora/visual equivalente em HUD:
"[máquina operando]" / "[máquinas param]" (síntese §5.2). Placas em pt-BR são **geometria**
(sem texto vivo embutido) ou Inkscape rasterizado — texto nunca por IA; glifos pt-BR **[NV]**
até auditoria de fontes. Escala 200% só afeta HUD, não a malha.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo nos 8 GLBs; zero extensões proibidas (Draco/meshopt/basisu/webp/quantização).
- [ ] Tris: máquina ≤2.000, esteira ≤800, painel ≤500, válvula ≤400 (medido por ferramenta, registrado no manifesto).
- [ ] Pivôs conferidos em engine: volante gira sem deslocar eixo; válvula gira no lugar; agulha do manômetro oscila ≤5°.
- [ ] Screenshot nativo (`--minimizado`) dos 3 estados lado a lado: correia/vapor distinguíveis a 15 m, sem depender de cor.
- [ ] Manifesto completo + snapshot CC0/original arquivado antes de qualquer cópia p/ `assets/`.

## 9. Riscos, alternativas e pendências [NV]

- Animação de correia/rolos: rotação por código vs clipe glTF — spike Bevy 0.20.1 **[NV]** (síntese §§12–13); fallback: rolos estáticos + carga translacionando.
- VFX de faíscas/vapor dependem de `bevy_hanabi` × CPU mesh-particles — decisão em spike **[NV]**; este briefing só nomeia os gatilhos.
- Inventário interno do Kenney Factory Kit **[NV]** (zip não auditado nesta sessão); se ausente a peça de esteira, modelar original (caminho já previsto).
- Constantes 8 s (tarefa) × 4 s/8 s (R Artesão) são GDD **[HIPÓTESE]** em parte — ticks de troca de estado são do sim, não da malha.
