# Insurgência — Lista mestra de assets necessários (pesquisa 2026-12-12)

> **Pesquisa longa, profunda e multilingue executada em 12/12/2026 por 11 subagentes em
> background** (ambiente 3D · personagens/animações · props/VFX · áudio SFX · música ·
> UI/fontes · 2D/texturas/cartazes · vídeo/motion · pipeline/licenças · auditoria local ·
> distribuição/loja), com verificação ao vivo em fontes primárias (docs oficiais de
> Bevy/Khronos/WCAG/Steamworks/GitHub/itch/Discord/YouTube/licenças dos detentores).
> Skills aplicadas: `create-game-assets`, `research`, `image`, `video`, `game-ui-ux`.
> Este documento é a **síntese do coordenador**; os relatórios dos subagentes são a base
> de evidência. Rótulos: **[EV]** verificado ao vivo em 12/12/2026 · **[NV]** não verificado
> — não usar como fato. Nenhum arquivo de jogo foi criado/alterado por esta pesquisa.

## 0. Âncoras, divergências e decisões transversais

### 0.1 Divergência de âncora **[EV local]**

O checkout atual é `feature/067-critico-ilha-meio` @ `f3f8e5e`, onde
`crates/sim/src/lib.rs` tem **5 linhas**, enquanto `origin/dev` tem **3.764 linhas**
(`git show origin/dev:crates/sim/src/lib.rs | wc -l`). As constantes de sim citadas
nesta síntese (barricada/ponte/alavancas/sincronia/gás/escudo, ciclo de coleta) foram
lidas pelos subagentes de `origin/dev` e do GDD (`docs/GDD - Insurgência.md`).
**Reconciliar a árvore antes de qualquer passe de arte casado a constantes numéricas.**
Há modificações pré-existentes no worktree (Cargo.lock, OBJETIVO.md, ROADMAP.md,
specs/067) que esta pesquisa não tocou.

### 0.2 Estoque atual **[EV local — auditoria]**

| Item | Estado |
|---|---|
| `assets/fonts/NotoSans-Regular.ttf` (+ `OFL.txt`) | **Único asset externo ativo** (SIL OFL 1.1, SHA-256 em `docs/governance/font-provenance.md`). Só peso 400. |
| Cliente Bevy (`crates/cliente/src/main.rs`) | 100% procedural: terreno 16×10, 4 ilhas topo/talude, 12 árvores, 8 rochas, avatar facetado sem rig, alvo de treino, câmera/luz, HUD de texto puro com polling por frame. Sem textura/UV. |
| `icon.svg` (raiz) | Ícone-padrão do **Godot** (robô) — legado/retirado, **não** é logo do jogo. Aposentar. |
| Sistemas do sim **sem representação visual** | Alavancas, barreiras, pontes, armadilhas, guardas PNJ, jogadores remotos, Súditos, Nós, ponto de coleta, escudo/gás — existem só na simulação/HUD-texto. São P0 desta lista. |
| `COPYRIGHT.txt:14` | Afirma "não há assets de terceiros", **desatualizado** frente à fonte OFL. Corrigir na implementação. |

Categorias **integralmente vazias** hoje: modelo em arquivo, textura em runtime, áudio,
música, ícone de UI, vídeo, animação/rig/partículas/skybox, fontes além da Regular.

### 0.3 Formatos/decisões técnicas (Bevy 0.20.1) **[EV]**

| Tipo | Decisão | Motivo verificado |
|---|---|---|
| Modelo 3D | `.glb` único, **sem** Draco/meshopt/quantização/extensões de textura glTF | Loader `bevy_gltf` 0.20.1 não suporta essas extensões; Blender exporta com tudo desligado, PNG/JPEG embutidos (Khronos glTF 2.0) |
| Textura | PNG autoria → embutida no GLB; KTX2 externo opcional posterior | Spec glTF só normatiza PNG/JPEG dentro do glTF; KTX2 via encoder BasisU externo (Apache-2.0) |
| Áudio | **OGG Vorbis** (master WAV arquivado fora do pacote) | `AudioLoader`: vorbis é default; wav/mp3/flac exigem features extras — defaults estão ligados (`crates/cliente/Cargo.toml:8` sem `default-features=false`) |
| Fonte | `.ttf`/`.otf` estáticos | `FontLoader` só aceita ttf/otf; suporte a variável **[NV]** |
| UI vetorial | SVG é **fonte de autoria**; runtime = PNG rasterizado offline | Sem loader SVG na 0.20.1 pinada |
| Vídeo | **Fora do cliente** (sem playback no core) | Sem módulo/loader de vídeo na 0.20.1; crates terceiros miram Bevy ≤0.19 **[NV]** |
| Partículas | Plugin `bevy_hanabi` 0.20 (MIT/Apache-2.0) **ou** CPU `Mesh3d` — decidir com spike | Bevy core não traz sistema GPU pronto na 0.20; compilação contra pin `=0.20.1` **[NV]** |
| Tetos (GDD §14.1) | Cliente ≤100 MB; pacote de módulo ≤25 MB; textura ≤2048²; personagem ≤10k tris | Orçamento viável por categoria na §11 |

### 0.4 Política de licenças para o pacote FOSS **[EV]**

**Aceitar:** CC0-1.0 · CC BY (3.0/4.0) com crédito preservado no repo+créditos ·
OFL-1.1 (fontes, com texto junto) · obra original com cessão escrita p/ FOSS/forks ·
ISC/MIT/Apache-2.0 (ferramentas/Chrome de UI). **Rejeitar no pacote distribuído:**
CC BY-SA (adaptação/loop/transcodificação gera derivado SA; fricção com DRM/forks) ·
qualquer `-NC` · qualquer `-ND` (loop/corte/sync = adaptação) · FMA-Limited ·
assinaturas pagas (Jamendo Licensing, Incompetech Standard — não transferem ao fork) ·
**QAL/Quaternius como pacote público de assets** (uso incorporado ao produto compilado é
permitido; redistribuir GLBs é vedado — só kits marcados CC0, kit a kit) · Mixamo/Unity
Asset Store como fonte de arquivo bruto · Paragon/Unreal-only · BBC Sound Effects
(pessoal/educação apenas) · previews de agregador (não licenciados). Poly Pizza:
licença **por modelo** no download, sem scraping/treino de IA. Toda aquisição exige
snapshot datado da licença + hash no manifesto (§11) — licença se verifica na página
do detentor, nunca em blog nem de memória. Estado em 12/12/2026 vs GDD §14.7
(19/11/2026): **sem mudança material** em Kenney/Quaternius/Poly Pizza; **ambientCG
entra como fonte nova confirmada CC0** (inclui previews e brutos em jogo);
OpenGameArt fetch direto 403 → **[NV]** até reabrir por canal permitido.

---

## 1. Ambiente 3D (arquipélago, 12 ilhas)

Base técnica: GLB Y-up, origem no chão, metros; `A-Veg` ≤800 tris, `B-Rocha` ≤400,
`C-Mod` modular ≤2.500, `D-Herói` ≤4.000 c/ partes móveis nomeadas, `F-Tile` ≤300/tile
2×2 m, `E` = shader/plano em código. Prioridades: P0 = slice jogável atual; P1 = ilha
completa do GDD; P2 = polimento.

### 1.1 Transversal

| Asset | Spec/P | Produção |
|---|---|---|
| Plataforma de ilha (heightfield procedural c/ platô) | E, P0 | Código (padrão já existente no cliente) |
| Talude/margem: blocos penhasco, canto, diagonal, tiles rio/areia/lama/terra | B/C/F, P0 | Kenney Nature Kit CC0 · KayKit Forest Free CC0 · tiles kkyqr CC0 |
| Mar / rio (scroll UV) / pântano-lâmina do Delta / cachoeira do aqueduto / espuma | E, P0 (greybox) → P1 shader | Código/shader; cachoeira original simples |
| Céu, neblina (Montanha/latente), sol+sombras, luz ambiente | código, P0 | `Atmosphere`+`DistanceFog`/`VolumetricFog` Bevy 0.20 (zero MB) |
| Nuvens low-poly ×3, skybox pré-filtrado de HDRI ≤1024² | A/P1 · P2 | Poly Pizza por modelo CC0 · Poly Haven HDRI CC0 derivado **[NV asset]** |

### 1.2 Rota Superior — Floresta · Montanha · Vale

| Asset | P | Produção |
|---|---|---|
| Árvore folhosa ×3, pinheiro/conífera, arbusto/samambaia/tufo de grama, junco/taboa | P0/P1 | Kenney Nature · KayKit Free · Quaternius subset CC0 (kit a kit) · kkyqr Scitizia Nature 64 CC0 |
| Árvore morta, tronco caído, toco; rochas/clusters; penhasco+caverna (Montanha); trilha de terra | P1/P0 | CC0 acima; item a item **[NV]** p/ mortos/Survival Kit |
| **Aqueduto completo: canal c/ arcos+pilares, bomba de madeira, filtro de carvão, roda d'água** | **P0** | **Gerar original** (nenhum pacote primário verificado cobre) |
| Caixa-d'água/torre do aqueduto | P1 | kkyqr City Kit CC0 (caixa-d'água elevada, bomba, estação de filtros) |
| **Alavancas da Montanha ×3** (ver §3.5), mirante do Vale, cata-vento, cerca+porteira, pilha de troncos/carvão | P0/P1/P2 | Alavancas originais; resto CC0/original simples |

### 1.3 Rota Central — Cidade · Industrial (Ocupação) · Greve

| Asset | P | Produção |
|---|---|---|
| Praça (calçamento), prédios baixos e 2–4 pavimentos (fachadas s/ interior), telhados (cerâmica/fibrocimento/dente-de-serra), ruas+calçadas+meio-fio | P0/P1 | kkyqr City Kit CC0 (GLB ≤1.500 tris, ≤150 KB) · Kenney City Commercial/Roads CC0 |
| Delegacia (landmark), banco/poste/quiosque/hidrante/lixeira; painel de propaganda (moldura em branco) | P1 | kkyqr street furniture CC0 · moldura original |
| Galpão/armazém c/ docas, **fábrica hero**, chaminés, silos, tanques, torre "taça", contêineres | P0/P1 | Kenney City Industrial CC0 + gabarito kkyqr; itens [NV] onde download indisponível (Brazil Buildings) |
| Trilhos retos/curvos, passagem de nível, estaçãzinha/doca | P0/P2 | Kenney Train Kit · kkyqr · Scitizia módulos 6,2 m — CC0 |
| **Maquinário da Greve** (motor sabotável, esteira, caldeira — ver §3.4), barricada pré-existente da Corporação | P0/P1 | Original sobre base Kenney Industrial |

### 1.4 Rota Inferior — Delta do Comércio (Mangue · Foz · Barca · Dique · Confluência)

| Asset | P | Produção |
|---|---|---|
| **Mangue-vermelho c/ raízes-zanca**, botões, pneumatofóros, ninfeia, capim-de-brejo | **P0/P1** | **Gerar original** (sem pacote verificável) |
| Lama+poças, palafitas, trapiche, canoa, barco de pesca | P0/P1 | Código + kkyqr (palafitas/trapiche/canoa/porto) · Kenney Watercraft — CC0 |
| **Barca de carga/travessia c/ toldo (Delta-3)** | **P0** | Original sobre casco Kenney (sem tema pirata) |
| **Ponte provisória construível** (ver §3.1), ponte definitiva de madeira, de concreto, de pedra em arco | P0→P2 | Provisória original; definitivas CC0 (Kenney Nature segments · kkyqr pontes) |
| **Dique/barragem c/ casa de controle**, muro de contenção, comporta | P0/P1 | Scitizia Nature 64 (barragem 36 m) CC0 · comporta original |
| Posto de coleta neutro (plataforma+caixas+toldo+sacas), posto de feira, doca fluvial, estacas/boia/rede | P0/P1/P2 | Composição CC0 (Kenney Survival · kkyqr feira/porto) |

### 1.5 Ilha Central

| Asset | P | Produção |
|---|---|---|
| Anel/base circular de gesso c/ 3 encaixes | P0 | **Original** |
| **Nó de Produção** (motor/silo+volante), **Nó de Comunicação** (torre treliça+antena+painel), **Nó de Segurança** (blindado+painel+grade) | **P0** | **Gerar original** — nenhum pacote cobre os 3 Nós |
| Mastros/bandeiras dos Nós (tecido trocável por material de equipe), prédio da Sede ao fundo (intacto — vitória não destrói) | P1 | Original · Kenney Commercial/kkyqr prédio estatal CC0 |

> Orçamento de seleção inicial (subconjuntos, nunca zips inteiros): KayKit Free
> (6,1 MB) + kkyqr City subset + Scitizia (832 KB) + Kenney Nature/Industrial/Train
> subsets GLB — folgado dentro de 25 MB; auditar tris/tamanho modelo a modelo **[NV]**.

---

## 2. Personagens: rig, funções, Súditos, PNJs, animais

### 2.1 Rig canônico `RI-HUM-01` (P0, fundação de tudo)

Um esqueleto humanoide único p/ 6 funções + Súditos + PNJs: 21–25 ossos de deformação
(`Hips→Spine→Spine1→Spine2→Neck/Head, Clavicle/UpperArm/ForeArm/Hand, UpperLeg/LowerLeg/
Foot`), sockets `Tool_L/R, Back, Belt_L/R, Headwear`, 4 influências/vértice, escala
1,55–1,85 m normalizada, origem nos pés. Clipes in-place (posição é do `Mundo`, sem root
motion), nomes ASCII estáveis. LOD por `VisibilityRange` manual do Bevy (LOD0 ≤ tetos
abaixo; LOD1 simplificado; impostor só p/ multidões distantes P2). **Não existe pacote
pronto correto p/ as funções** — estratégia: rig+silhuetas originais + animações CC0
retargetadas (**KayKit Character + Tool Animations**, verificado CC0: hammer/dig/chop/
saw/lockpick/holding) + Kenney (diversidade corporal/acessórios, sem mapear rótulos de
gênero à função). Mixamo/Unity **excluídos** como fonte de arquivo bruto (restrições
incompatíveis com repo FOSS). Quaternius fauna/animação só sob QAL (incorporado, nunca
pacote público) e bases ~13k tris excedem o teto — não usar como estão (só após decimação e decisão jurídica, se um dia forem usadas).

**Biblioteca comum mínima (retargetar KayKit/Kenney):** `idle, walk, run, interact,
tool_work, dig/chop_work, holding_tool, hit, down` (queda sem gore) — P0; `wave, sit,
block, crouch_walk` — P0/P1. **Originais obrigatórios:** `cough_recoil`, `stumble_back`
(expulsão por gás), `collect_channel`, `leaflet_throw/distribute`, `talk_loop`,
`negotiate_trade`.

### 2.2 As seis funções (modelo+roupa+ferramenta originais sobre RI-HUM-01; P0 todas)

| Função | Silhueta/ferramenta-assinatura | Animações específicas |
|---|---|---|
| Intelectual | Vertical; prancheta+pilha de panfletos, mapa enrolado nas costas | `leaflet_throw`, `speech_gesture`, `point_mark`, `plan_channel` (3 s) |
| Artesão | Quadrada/larga; avental, martelo, bigorna-maleta de campo implantável | `build_channel`, `trap_install`, `sabotage_channel` (4 s), `carry_walk` c/ tábua |
| Agitador | Inclinada/triangular; capuz-ofício **dobrado**, alicate, rolo de cartazes | `crouch_walk`, `sabotage_strike`, `whisper_rumor`, `signal_greve`, `lockpick_panel` |
| Camponês | Baixa/larga; enxada ao ombro, alforje/saco | `collect_channel`, `hoe_swing_low`, `hoe_shoulder_toggle`, `call_militia` |
| Guerreiro | Bloco vertical; **escudo-piquete** retangular (não medieval) | `shield_bash`, `raise_shield_ally`, `charge_pike`, `plant_line` |
| Aliança Mercantil | Geométrica; bolsa transversal, livro de rotas, balança de prato implantável | `negotiate_trade`, `route_channel`, `post_monopoly`, `weigh_goods`, `boycott_gesture` |

Orçamento: corpo+roupa 4.000–6.500 tris (props ≤800 ea.), LOD1 ≤2.500. Retratos: busto
3/4 por função (P1; ícone-vetor P0) — variação corporal ortogonal à função, nunca por
etnia/gênero/religião (§13.5); sem facial rig completo no MVP.

### 2.3 Variantes assimétricas Comuna × Corporação/Estado (P1)

Mesmo `RI-HUM-01` e biblioteca de trabalho; **geometria própria** (não recolor): colete
utilitário gasto×padronizado, ferramenta manual×elétrica de mesma silhueta, escudo de
tábuas×composto liso, balança de feira×bancada padronizada. Cor de equipe = faixa/peça
geométrica, nunca pele/aura. Sem marcas reais identificáveis **[NV revisão por asset]**.

### 2.4 Súditos e PNJs

| Entidade | Modelo/anim. chave | P | Tris alvo |
|---|---|---|---|
| Súdito Trabalhador | RI-HUM-01 reduzido; `carry_walk, work_loop, cough_recoil` | P0 | ≤2.500 |
| Súdito Propagandista | alforje de panfletos; `leaflet_distribute_loop` (conversão troca só faixa/prop) | P1 | ≤2.500 |
| Súdito Miliciano | escudo-piquete menor; `guard_idle, block, push` | P1 | ≤2.800 |
| Guardas da ilha (4→8) | Corp padronizado; `patrol_walk, alarm_gesture, radio_call, block` | P0/P1 | ≤4.500 |
| Policial | ref. Townsfolk CC0 c/ rádio (refazer insígnia; testar no Bevy **[NV]**) | P1 | 2.900–4.200 |
| Trabalhador de negociação (Greve) | original por ofício; `talk_loop, listen_nod, point_*` | P1 | ≤4.000 |
| Defensor de elite | silhueta ampliada; `heavy_bash, resist_rumor_recoil` | P1 | ≤8.000 |
| Negociante neutro | balança de bancada+livro; `negotiate_trade, weigh_goods, sit` | P1 | ≤4.000 |

### 2.5 Animais (espécies = proposta, GDD não nomeia **[HIPÓTESE]**)

Rig quadrúpede próprio (sem retarget humanoide): porco-do-mato genérico (ameaça do
Aqueduto: `run_charge, root_ground`, P0/P1), veado/cervo ambiente (P1), capivara de
margem e ave ao longe (P2). Morte = fuga/despawn/fade, sem gore. Fontes de referência
sob QAL/CC-BY por modelo **[NV jurídico]** — preferir original low-poly 800–2.500 tris.

### 2.6 Ícones de função (vetor original, teste 16 px)

Prancheta c/ panfleto · martelo+bigorna · alicate+apito · enxada+alforje · escudo-piquete ·
balança+livro — mais trabalhador (alforje), propagandista (papéis), miliciano (escudo
menor), guarda (escudo+apito), negociante (balança). Ver §7 p/ conjunto completo de ícones.

---

## 3. Props, estruturas de desafio e marcadores de estado

Convenções: metros, Y-up, origem na base, pivôs nomeados; estados = **malhas separadas**
trocadas por sistema (não morph); alvo <500 tris (simples) / <2.000 (máquina); MVP em
primitivas procedurais (coerente com greybox §13.2), GLB depois. Dimensões [HIPÓTESE] do
GDD marcadas; onde sim (`origin/dev`) diverge, vale a nota.

### 3.1 Construção

| Item | Estados/specs | P |
|---|---|---|
| Barricada | intacta (3×2 m [HIPÓTESE], 200 PV) / danificada (tábua caída) / destruída (pilha de destroços) | **P0** |
| Ponte Provisória (Delta) | esqueleto→tábuas por terços→pronta (oscilação ±0,02 m)/danificada/destruída flutuante; 60 PV, 45 s | **P0** |
| Linha de Defesa (Guerreiro R) | estacas sobem em sequência, linha 8 m/8 s — visual de escudos fileira, não energia | P1 |
| Andaime de canteiro (apoio) | baia 2,5 m procedural | P2 |

### 3.2 Oficina de Campo, Armadilha, Máquinas da Greve

| Item | Estados/specs | P |
|---|---|---|
| Oficina de Campo (Artesão W) | banca+toldo+caixotes montando/expirando; raio 5 m, 45 s | P1 |
| Armadilha Improvisada | armada (mandíbulas+prato, disco de camuflagem Ø2 m)/disparada (snap 0,08 s); raio 1 m, imobiliza 2 s, dura 60 s, máx. 3 | **P0** |
| Máquina operando / sendo sabotada / parada | correia animada, vapor, vibração / faíscas+fumaça+correia solta / óleo+parada; sabotagem 8 s (tarefa) e 4 s (R Artesão) | P1 |
| Esteira transportadora; painel de comando+vávula | rolos+carga móvel / manômetro+2 alavancas | P1 |

### 3.3 Aqueduto (Floresta) — peças soltas → instaladas

Bomba de madeira (braço c/ pivô) · filtro de carvão (caçamba+carvão) · roda d'água Ø1,9 m
(8 pás, eixo c/ pivô, respingos) — ordem bomba→filtro→roda sob ataque. P1 (ambiente P0 em §1.2).

### 3.4 Alavancas (Montanha ×3) e Placas de Sincronia (Central)

| Item | Estados | P |
|---|---|---|
| Alavanca ×3 (ordem por id, janela 240t, erro 60t, orçamento 1.350t) | neutra (−35°, entalhe I/II/III)/acionada (+35°, trava)/erro-reset em cascata — leitura por forma, não só cor | **P0** |
| Placa de sincronia (janela 150t=5 s) | ociosa (laje 1×1 m)/sinalizando 1–2 (lâmpada âmbar+3 segmentos)/pronta 3/3 (verde+cancela)/falha (vermelha+bicos de gás §4) | **P0** |

### 3.5 Pontos de coleta (18 no GDD: 6 Superior + 10 Delta + 2 Central)

Totem 1,6 m + 3 caixotes; estoque lido por **altura da pilha**; estados cheio/minguando/
esgotado/destruído. Variantes por ícone entalhado: Materiais (tábuas+toras, P0) ·
Suprimentos (sacos+fardos, P0) · Ouro (baú+moedas, P1). ⚠️ Divergência GDD (3 un/6 s,
raio 4 m, 30 PV, respawn 60 s) × sim protótipo (5/3 s, raio 1 m) — reconciliar (§0.1).

### 3.6 Bandeiras, marcadores de ilha, Ilha Central, Delta móvel

| Item | Spec | P |
|---|---|---|
| Mastro neutro (tecido enrolado)/bandeira Comuna (terracota, desfralda)/bandeira Corporação (grafite+listra) | 6 segmentos c/ pivô, onda procedural | P1 |
| Placa-obelisco de estado da ilha | símbolo entalhado por estado (Latente→Reconvertido) + barra segmentada — forma+número, daltonismo-safe | **P0** |
| Névoa de ilha Latente (anel baixo, dissipa na conversão) | reusa parâmetros do gás §4 | P1 |
| 3 Nós (produção/comunicação/segurança) + painel de Resistência (10 blocos) | estados íntegro/inativo-por-dano/convertido (§1.5) | P1 (visual P0) |
| Carroça de carga (rodas por distância), carrinho de mão, barca chata c/ toldo, marco de rota temporária | sem animal modelado **[NV subsistema]** | P1/P2 |

Referências CC0 verificadas p/ importação posterior: Kenney Factory/City/Roads/Pirate
(simples, sem tema), OGA pontes/barreiras/caixotes — nomes internos de zip **[NV]** até
auditoria do download.

---

## 4. VFX materiais (sem magia — Pilar II)

Regra: nada de aura/anel de energia/feixe; brilho só com fonte física (metal quente,
lâmpada, sol). Partículas em `bevy_hanabi` (billboards, textura radial original) ou
mesh-particles p/ papel/lascas. Contagens são **[proposta de arte, NV medição]**.

| Efeito | Núcleo visual | Liga | P |
|---|---|---|---|
| Canalização genérica | ferramenta no alvo + poeira em pulsos + anel de giz Ø1,6 m (progresso diegético) | todas (interrompe = some) | **P0** |
| Construção/poeira de canteiro | burst cinza-marrom + lascas-mesh balísticas | barricada/ponte/oficina | **P0** |
| Propaganda | 30–60 folhas-mesh A4 c/ texto borrado original, flutter, pousam; vida 4 s | conversão 120t, reversão 90t | **P0** |
| Escudo | escudo **físico** + trinca por material/faixa de absorção (não bolha) | 250 absorção/5 s, −15% contínuo | **P0** |
| Gás lacrimogêneo | aerossol branco-cinzento **baixo** (não verde), 3 s + tosse visual do alvo | 8 HP/s×3 s, expulsão | **P0** |
| Sabotagem | faíscas balísticas com queda+esfriamento + fumaça + óleo | R Artesão / tarefa Greve | P1 |
| Impacto corpo-a-corpo | recuo+poeira/lascas no contato, sem arco luminoso; evento de animação dispara | `atacar_forte` (2 m) | **P0** |
| Conversão de Súdito | para de atacar, recebe/distribui papel, faixa troca de cor | Propaganda | **P0** |
| Invisibilidade-sombra | agachar + alpha Mask 0,15 + sombra desligada junto a estrutura | Fuga pelas Sombras 3/5 s | P1 |
| Lama d'água/respingo; vapor (jato cônico+vão junto ao bocal); pulso de autogestão (sino+bandeiras+papéis no mesmo tick 900t) | anéis no passo; nuvem de condensado; sem onda mágica | Delta/Fábrica; ciclo 30 s | P1 |

---

## 5. Áudio: SFX/foley diegético, vozes e ambientes

Formato de entrega: **OGG Vorbis** (master WAV fora do pacote); one-shots mono
96–128 kbps, loops estéreo 128–160 kbps, pico ≤ −1 dBTP. Fontes licenciáveis verificadas:
**Kenney** (Impact/UI/Interface/RPG, CC0) + **Freesound por som** (filtrar CC0/CC BY;
excluir CC BY-NC; badge por som) + OGA CC0 por item. **Fora:** BBC (restritiva),
Sonniss/99Sounds sem redistribuir WAV bruto no repo (masters fora/`gitignore`+manifesto).
Toda linha de catálogo = título/autor/URL/licença+URL/data/edições/hash no manifesto.

### 5.1 Catálogo por sistema (exemplos-fonte verificados ao vivo)

| Sistema | Sons necessários | P |
|---|---|---|
| Movimento | passos terra/pedra/madeira/poça/lama (fatiar pools CC0), roupa, respiração de Fôlego-baixo ♂/♀ (CC0) | P0 |
| Coleta | 3 timbres materiais (metal↔Materiais, couro↔Suprimentos, madeira) + "fechou" seco composto — sem jingle de moeda eletrônica | P0 |
| Construção | martelo fatiado por evento (pitch ±3%), serra, machado, corda rangendo/tensionando, ranger de madeira, assentamento final | P0/P1 |
| Habilidades (24) | esqueleto por canalização: cast material / loop de trabalho / completa seca / **interrompida = estalo 0,3 s** / erro surdo. Arquétipos: impacto, escudo, armadilha, vapor de sabotagem, escambo em moedas-na-mão, papel de propaganda | P0/P1 |
| Propaganda | papel sacudindo/folheando (cast) + **conversão = ducking de vozes por 2 s** (não é arquivo; legendar "[a multidão silencia]") | P0 |
| Desafios | clique de alavanca + tríade ascendente 1-2-3 (pitch +0/+2/+4) / reset surdo · sincronia 1/2/3 cliques+confirmação · gás hiss+tosse ♂/♀+baque de expulsão (gravar) · alarme Industrial (2 fontes CC0) · apito-sino Floresta (gravar) | P0 |
| Eventos de ilha | convertida = swell→silêncio+papel · reconquistada = alarme distante · autogestão = camadas das ilhas+aplauso contido (sem orquestra) · sabotagem = ganho do loop → 0 | P0/P1 |
| UI | clique/foco-gamepad/volta (Kenney), erro surdo, compra em moedas. Evitar packs sci-fi | P0 |
| Vozes curtas | esforço/respiração/tosse neutros (CC0/gravar); murmúrio de negociação e alto-falante **gravar em pt-BR** (multidão estrangeira não é "neutra"); fala inteligível = P2 c/ casting/cessão/legendas | P0/P1/P2 |
| Ambientes (loop) | Floresta manhã (aves+vento CC0) · Cidade (multidão+rua CC0) · Industrial (fábrica+ventiladores CC0) · Delta (bed original pântano BR; componentes CC0) · noite/chuva (P2) | P0 |

### 5.2 Acessibilidade sonora (§12.4)

Todo evento tem **assinatura sonora + legenda textual + redundância visual** — desligar o
áudio não remove informação. Legendas-modelo: `[alavanca — 1 de 3]`,
`[sincronia — 2 participantes]`, `[gás lacrimogêneo — tossindo]`,
`[estalo — habilidade interrompida]`, `[a multidão silencia por 2 s]`, `[máquinas param]`.
Ver §7 p/ barra de legendas (WCAG/XAG).

---

## 6. Música e ambiente adaptativo

| Camada | Conteúdo | P | Situação GDD |
|---|---|---|---|
| Ambiente diegético por ilha (stems A) | room tone Floresta/Cidade/Industrial/Delta/Central + embarque; loop 45–60 s, ≤2 camadas/ilhas | **P0** | Conforme §13.4 |
| One-shots de contexto (stems C) | alarmes, cliques, partida/parada de máquina, ranger, válvula/tosse, estalo 0,3 s, papel | **P0** | Conforme |
| Silêncios (stems D) | conversão (ducking) e parada de sabotagem são **mixagem**, não arquivos | **P0** | É a "recompensa" canônica |
| Pulso percussivo de trabalho (stems B) | martelo/bigorna/pá em ritmo de tarefa, intensidade I0–I3 por pulso de 30 s | P1 | **Zona cinzenta:** não-orquestral, mas trilha externa — exige **emenda explícita ao GDD §13.4** ou módulo pós-MVP desligável |
| Temas melódicos, sting de vitória/derrota, créditos musicais | menu/lobby, pós-partida | P2 | Desvio pós-MVP, módulo opcional |

Fontes: Freesound CC0/BY (ambiente/one-shots P0), Commons/Openverse e FMA **só CC0/BY**
por faixa (4 camadas de direitos conferidas), Incompetech CC BY 4.0 c/ crédito exato
(precisão: paga não transfere a fork); Musopen só partitura/estudo; Jamendo/Bandcamp
sem cessão escrita = fora. Cultura viva BR (maracatu nação, frevo, congada): só por
**encomenda a mestres reais**, paga, c/ crédito coletivo e cessão CC0/BY das 4 camadas —
nunca "tambor genérico" nem repertório sagrado sem consulta aos detentores. Áudio é
**apresentação do cliente**: nunca entra no `sim`/hash determinístico. Cruzamento de
stem por volume (fade 2 s, padrão do exemplo oficial Bevy) — sem plugin novo.

---

## 7. UI/HUD: fontes, ícones, componentes, telas, acessibilidade

Engine (Bevy 0.20.1) **[EV]**: Flexbox/Grid + `Val::Em/Rem` + `UiScale` + widgets
`bevy_ui_widgets` (Button novo — o antigo está deprecated) + `ImageNode`/`InlineImage`;
foco por setas/`auto_directional_navigation`; **sem SVG em runtime e sem safe-area API**
(inset manual); `bevy_feathers` não é p/ HUD de jogo. HUD atual (texto absoluto +
polling/frame) é o anti-exemplo a remover: raiz em contêineres ancorados, referência
1920×1080 lógica c/ política *expand*, HUD dirigido por **eventos** do espelho local.

### 7.1 Fontes (todas SIL OFL 1.1, verificação ao vivo)

| Família | Pesos a vendorizar | Uso |
|---|---|---|
| **Noto Sans** (manter) | completar 600/700/800 estáticos completos (hoje só 400) | corpo, diálogo, legendas |
| **Oswald** (nova, display) | 500/600/700 | título, ilha, números grandes, contador de sincronia |
| Anton 400 (opcional) | P1 | logo/tela-título apenas |
| Noto Sans Mono 400/700 | P1 | números tabulares, debug/hash, catálogo |
| Atkinson Hyperlegible Next 400/700 | P1 | toggle "alta legibilidade" |

Aquisição via Fontsource/Google Fonts só `.ttf` completos (não subsetar sem provar
fallback); auditoria de glifos pt-BR/DE pendente **[NV]**: `ÁÀÂÃÉÊÍÓÔÕÚÇ…ª º ß ẞ – — ‘’“”•×↑↓←→`
+ `INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO`. Emoji nunca é fonte — símbolo vira ícone-imagem.
`OFL.txt`+copyright de cada família junto ao binário; conferir Reserved Font Names.

### 7.2 Ícones (brief: SVG mestre 512², silhueta 1–2 cores, legível 24 px, sem texto/magia)

| Grupo | Conteúdo | P |
|---|---|---|
| **24 habilidades** | Intelectual: megafone+punho, panfletos, lupa-engrenagem, prancheta-mapa · Artesão: barricada, bancada, armadilha, chave-engrenagem trincada · Agitador: punho, silhueta tracejada, balões de fala, multidão+faixa branca · Camponês: cesto+seta, enxada, broto, fileira+estandarte · Guerreiro: punho-impacto, escudo, chevrons, fileira de escudos · Mercantil: ciclo de troca, rota entre ilhas, loja-cadeado, rota riscada | P0 (interino c/ curadoria → original) |
| Recursos/status | Ouro, Materiais, Suprimentos, Fôlego (pulso — ≠ Vida coração), XP, PV, tempo, equipe | P0 |
| Itens tier 1–3 | Bandagem de Lona, Alavanca-item, Ração, Capacete de Milícia, Bigorna Portátil (pipas 1–3 + cadeado na Comuna) | P0 |
| Estados de ilha | Latente, Preparado, Ativo, Contestado, Convertido, Reconvertido, bloqueada, Ilha Central — **forma+rótulo**, cor redundante | P0 |
| Sincronia | pendente/pronta/falha (arco + "N/3" + contagem) | P0 |
| Prompts de controle | Kenney Input Prompts CC0 (KB+Xbox+PS genérico) ao tamanho de exibição; tecla-em-branco+texto p/ remapeamento | P0 |

Fontes interinas verificadas: **Game-Icons.net CC BY 3.0** (atribuição **por ícone**,
curadoria anti-fantasia; ex. `delapouite/barricade`, `skoll/fist`, `skoll/talk` ✅) ·
**Lucide ISC** (chrome de UI, não slots) · **Kenney CC0** (andaime de painéis/prompts).
Destino final: conjunto **original** das 24 + itens + estados. Entrega: mestre SVG em
`assets/ui-src/`, PNG RGBA 256 px (habilidade/item), 128 px (recurso/estado), 64 px
(marcador); painéis 9-slice; ledger por arquivo.

### 7.3 Componentes e telas

| Peça | Spec mínima | P |
|---|---|---|
| Tokens | painel 9-slice, botão 5 estados (foco ≠ só cor), slider, checkbox, radio, scrollbar, tooltip, modal, toast | P0 |
| Slot Q/W/E/R | alvo ≥56 lógicos; keycap do dispositivo ativo; recarga **cônica+segundos** (shader próprio **[NV]**); sem-Fôlego = dessatura+pips; passiva sem varredura; ult maior c/ selo | P0 |
| Contador de sincronia | centro, anel 3 segmentos + "N/3" Oswald + 5,0→0,0s; nunca coberto pelo painel | P0 |
| Canalização | barra HUD inferior-central (nome, %, segmentos) + interrompida some em 0,8 s | P0 |
| Painel de recursos do time | ícone+número tabular, "Reserva do time", flutuadores +N/−N | P0 |
| Vitais/painel de equipe/minimapa | PV+Fôlego+XP; 5 membros c/ anel de ult por **preenchimento**; minimapa esquemático por nós (não screenshot), legenda dos 6 estados | P0/P1 |
| Prompt contextual (F), banner de objetivo, barra de legendas, contador de presença ("2 ⚠ ×2") | gesto ≤2 m/≤1 s; legendas por §5.2 | P0 |
| Loja/Oficina (grade focável, cadeado tier 2/3 fora da Comuna), mapa completo (M), cursor próprio | — | P0–P2 |
| Telas | Título → Lobby (futuro) → Embarque (6 cartas) → Partida; Pause/Settings em pilha c/ foco inicial; Pós-partida; Replay; Créditos (OFL/CC-BY/ISC listados) | P0–P2 |

Acessibilidade (WCAG 2.2 + XAG verificados): texto ≥4,5:1, gráficos ≥3:1, 200% de
escala via `RemSize` (mínimos 18 px PC / 26 px TV @1080p), alvos ≥24 CSS px (usar ≥44),
foco visível não-obscurecido (2.4.11), legendas ≤2 linhas c/ direção+emissor, alto
contraste 7:1 configurável, daltonismo só troca paleta (formas intactas). A janela de
5 s **não** se estende por acessibilidade (decisão do GDD) — mitigar com antecipação.

---

## 8. 2D: texturas, cartazes, concept/key art e identidade

Direção (brief único, travar em `assets/art-direction-brief.md`): low-poly facetado,
textura só de apoio (dessaturada p/ paleta §13.3 [HIPÓTESE]), Corporation = frio/
ordenado/serial × Comuna = quente/manual/sobreposto; grupo ≥2 em cenas de tomada;
**texto nunca em modelo de imagem; logo nunca por IA**.

### 8.1 Texturas/materiais (conjuntos diff+nor+rough; embarque 512–1024², tile 3×3)

| Superfície | P | Fonte CC0 verificada |
|---|---|---|
| Concreto Cidade, chapa/ferrugem Industrial, tábuas ponte/barricada, terra Forest, lama Delta | **P0** | Poly Haven (1K descendido) · ambientCG — CC0 os dois |
| Pedra/talude, gesso Ilha Central, água rasa (gerar+costurar seam), decals de desgaste (6–8 alpha), poça | P1 | Poly Haven · decal = produzir (Krita); ambientCG decal **[NV item]** |
| Grama-chão, fachada detalhada (moodboard), telhas | P2 | CC0 acima |

Normal em GL é `nor_gl` (linear,≠sRGB); cartaz/placa = plane fino (não `ForwardDecal`
no MVP); API exata de sampler/repeat na 0.20.1 **[NV]**.

### 8.2 Sistema de cartazes/panfletos (mecânica visual da Propaganda)

Templates em **Inkscape** (texto vivo `<text>`, PNG 2× + SVG fonte): COM-1 "chamado" ·
COM-2 "assembleia" · CORP-1 "aviso oficial" (protocolos/caixa-alta) × 3 estados
(intacta/disputada/libertada-reconquistada; kit único de desgaste em Krita: vinco,
umidade, rasgo, fita). Fontes OFL verificadas p/ lettering: **Anton** (Comuna) ·
**Oswald** (Corp) · **Archivo/Archivo Black**; Bebas Neue **[NV]** até confirmar.
Formatos: lambe A3/A2 (1024×1448), panfleto A4, faixa 4:1, estêncil 1:1, placa ILHA-1
(×12 ilhas), aviso-carta, banners de facção. Cada cartaz com informação tem `alt_text`
no manifesto + mesma frase no HUD/log. Cartaz histórico WPA (Commons, PD por arquivo):
**só moodboard interno** — nunca textura embarcada sem contexto/edição.

### 8.3 Concept/key art e retratos

| Peça | Qtd/uso | P |
|---|---|---|
| Key art hero (mestre 3840×2160, 3 rotas→Ilha Central, grupo ≥2/rota) | título/loja/OG | P0 — **comissionar** c/ cessão FOSS ou rascunho (brief §prompt na pesquisa) + repintura |
| Concept por rota×estado (5 cenários nomeados × 2) | loading + referência de ambiente | P1 |
| Closes materiais (coleta, cartaz, máquina+alavanca, ponte) | referência p/ modelagem texturizada | P1 |
| **Murais in-world ×3** (1/rota, tema trabalho coletivo, sem líder retratado) | parede 2048×1024 | P1 — comissionar muralista pt-BR |
| Turnarounds Súdito/segurança | silhueta+paleta | P2 |

### 8.4 Identidade

| Entregável | Spec | P |
|---|---|---|
| Marca vetorial (direção: 3 ilhas+pontes→centro; testar 16 px/mono) + lockups | SVG mestre + PNG 2048 | **P0** |
| Substituir `icon.svg` Godot; favicon conjunto (ico 16/32/48, SVG any, touch 180, manifest 192/512) | P0 (site) | export da marca |
| Ícone app/janela Bevy PNG 256/512 | P1 | export da marca |
| OG image 1200×630 c/ `og:image:alt` · GitHub preview 1280×640 <1 MB | derivam da key art | P0 |

---

## 9. Vídeo e motion (sem playback embarcado)

**Arquitetura:** sequências nascem como **câmeras in-engine por evento da sim**
(entrar, sincronia+falha, conversão, greve, autogestão, vitória/derrota) — um sistema
só (trilhas keyframe + gatilhos), puláveis, c/ modo "reduzir movimento". Vídeo é
**produto de captura offline** (dump `Screenshot`→encode FFmpeg; spike determinístico
headless **[NV]**, fallback captura de janela).

| Peça | Spec | P |
|---|---|---|
| Biblioteca-mestra de capturas (5–30 s limpos/ilha/sistema) | 1080p+vertical nativos | P0 |
| Loop tela-título (in-engine ao vivo, não arquivo) + vinheta de abertura pulável 8–15 s | câmera lenta Ilha Central | P1 |
| Vinhetas de ilha ×12 (template único; nome em UI, nunca no plano) | 4–6 s cada | P1 |
| Sequências de sincronia (sucesso+falha c/ gás), greve, conversão, autogestão 15–20 s; telas vitória/derrota animadas (UI+loop) | captions de evento do log | P0/P1 |
| **Trailer principal 60–90 s** | 1920×1080@30, H.264 ≥8 Mbps + AAC 48 kHz; Steam = **open captions queimadas** (mudo-legível); YouTube = `.vtt` pt-BR. Estrutura: hook gameplay 5 s → premissa → coletar/propaganda/sincronia → greve → montagem → autogestão → arquipélago → end slate | P0 |
| Teasers 15 s vertical (1080×1920)/horizontal; cortes 6 s (microtrailer Steam auto) e 30 s | ≤60 s evita bloqueio Content-ID em Shorts | P1/P2 |
| Clips de devlog (rolantes), tutorial externo opcional (5 peças) | legendados, caps. WebVTT | P1/P2 |
| Export de replay em vídeo | re-sim determinístico + câmera roteirizada + **captions geradas do log de eventos** | P1 |
| GIF/WebM p/ docs/README (≤10 MB, alt-text adjacente); poster do trailer (frame s/ texto); end slate/logo sting | WebM VP9 pref.; GIF ≤30 fps | P0 |
| Motion de UI | transições ≤300 ms, pulso de minimapa (forma+escala), foco de botão; respeitar reduzir-movimento | P0 |

Pipeline programático: **Hyperframes (Apache-2.0)** p/ cards/reframes/GIF/WebM/legendas
queimadas; Remotion é source-available proprietária (Company License) — só com
enquadramento escrito **[NV]**. FFmpeg LGPL p/ encode local (auditoria só se embarcar).
Vídeo por IA **fora dos canônicos** (termos divergentes; texto sempre overlay).
WCAG 2.2 SC 1.2.2 é o piso de legendas (incl. sons não-fala).

---

## 10. Distribuição: loja, comunidade, press kit

Dimensões **verificadas nas docs oficiais em 12/12/2026** (tamanhos antigos Steam de
blog estão obsoletos desde ago/2024). Masters únicos: logo SVG (cor/mono/reverso) ·
símbolo legível a 32 px · key art limpa s/ texto (composta de frame in-engine) ·
≥5 screenshots mestres ≥1920×1080 rotulados PT/EN · fact sheet 1 pág. PDF+PNG.

| Canal | Assets (dimensão verificada) | P |
|---|---|---|
| Steam loja | Small 462×174 · Header 920×430 · Main 1232×706 · Vertical 748×896 · fundo 1438×810 (opc.) | P1 |
| Steam biblioteca | Capsule 600×900 · Header 920×430 · **Hero 3840×1240 PNG sem texto** · Logo transparente 1280 larg./720 alt. · Shortcut 512² · App Icon 184² JPG · Event Cover 800×450/Header 1920×622 | P1/P2 |
| Steam regras | cápsulas só arte+nome+subtítulo; texto de evento só via Artwork Override temporário; screenshots = gameplay real | — |
| itch.io | cover 315:250 (recomendado 630×500) · 3–5 screenshots · trailer por embed YouTube/Vimeo (mestre = Steam) | P1 |
| GitHub | social preview 1280×640 <1 MB · avatar ~500² · hero README ≤10 MB | P1 |
| Discord/YouTube/Twitch/Telegram | ícone 512²/800² · banner 960×540 (boost) · invite 1920×1080 · YT banner 2560×1440 c/ zona segura 1235×338, thumb 3840×2160, Shorts 2160×3840 · Twitch perfil 256², banner 1200×480 | P1/P2* |
| Press kit | fact sheet + logos mono/reverso sobre Library Hero; template **`presskit.html` MIT** (não o GPL legado) | P1 |
| Ligas/servidores | cartaz torneio SVG A4, certificado, one-pager PT (PDF/PNG), post de resultado | P1/P2 |
| Site/docs | OG ≥1200×630 ≤8 MB · favicon/touch (MDN) · diagramas SVG master (PNG ~2400 + dark/light) | P1/P2 |

Itens sem dimensão oficial publicada (banner itch, foto Telegram, offline Twitch,
Server-Profile Discord...) = **[NV]** — revalidar no painel, não copiar de blog.
*P1 só com canal/trailer; senão P2.

---

## 11. Pipeline, manifesto, QA e orçamento

### 11.1 Estrutura em `assets/` (proposta)

```
assets/
├── modulo.yaml            # manifesto do pacote (id, versão, protocolo)
├── manifest.json          # proveniência por arquivo (hash, licença SPDX…)
├── LICENSES/              # textos integrais (CC0-1.0, CC-BY-4.0, OFL-1.1…)
├── REUSE.toml             # anotações REUSE 3.3 por diretório (dep5 depreciado)
├── core/fontes/ core/ui/
├── modulos/<id>/{personagens,mapas,texturas,audio,ui,fontes,regras}/
└── greybox/               # placeholder procedural em código — SEM binário
```

Fontes editáveis (`.blend`, WAV masters, SVG, `.kra`) ficam **fora** do pacote
(ex.: `tools/originals/`). `sha256_conteudo` do módulo = SHA-256 sobre linhas
ordenadas `caminho\0sha256hex` de todos os arquivos (excl. manifesto/yaml) — é o
valor do handshake (§14.2). Campos mínimos por asset: `id, caminho, tipo, estado
(greybox/final/planejado), licenca_spdx, fonte_url, autor, data_aquisicao, sha256,
bytes, restricoes, tecnico{triangulos, textura_max, alpha, loudness}, verificacao
{glTF-Validator, raster-QA, em-engine, aprovado_por}`.

### 11.2 QA fail-closed (ordem)

1. Registro no manifesto **antes** da cópia p/ `git` (§14.7) → 2. snapshot da licença
em `LICENSES/` → 3. hash de origem (conversão gera novo hash+edição) → 4. normalização
Blender (transforms, pivô, colisão separada) → 5. **glTF-Validator** (Khronos) →
6. allowlist de extensões (rejeitar Draco/meshopt/basisu/webp/quantização/GPU-instancing)
→ 7. teto de tris → 8. raster QA (alpha real, escala nativa, contact-sheet) →
9. textura ≤2048² s/ ICC → 10. áudio `loudnorm`/`ebur128` (true-peak ≤ −1 dBTP) →
11. fonte OFL junto + RFN → 12. Σ bytes por categoria/pacote → 13. smoke no cliente
minimizado em resolução nativa.

### 11.3 Orçamento (proposta de engenharia, tetos do GDD)

| Categoria | Pacote ≤25 MB | Cliente ≤100 MB |
|---|--:|--:|
| Personagens+mapas GLB | 10,0 MB | 48 MB |
| Texturas (PNG→KTX2) | 8,0 MB | 28 MB |
| Áudio OGG | 4,0 MB | 14 MB |
| UI rasterizada | 1,5 MB | 5 MB |
| Fontes TTF | 0,5 MB | 2 MB |
| Regras/dados | 0,9 MB | 2,5 MB |
| Manifesto/licenças/margem | 0,1 MB | 0,5 MB |

Vídeo/masters/distribuição **não** embarcam no cliente (ficam em `docs`/loja).

---

## 12. Ordem de produção recomendada

0. **Reconciliar a âncora** (§0.1) e corrigir `COPYRIGHT.txt`; aprovar brief de arte,
   direção de marca (logo) e arte-hero — são as travas de todo o resto.
1. **Spikes bloqueantes:** importação+animação glTF/`RI-HUM-01` no Bevy 0.20.1 pinado;
   `bevy_hanabi` × CPU; captura determinística p/ vídeo; KTX2×PNG embutido; API de
   eventos de clipe/VisibilityRange da **0.20.1** (docs "latest" podem divergir).
2. **P0 fundação:** fontes (Noto completar + Oswald) c/ auditoria de glifos; tokens de
   UI + HUD por eventos (remover absoluto/polling); prompts Kenney.
3. **P0 elenco/protótipo:** `RI-HUM-01` + 6 silhuetas greybox + props-assinatura +
   biblioteca KayKit retargetada + clipes de gás; Súdito-trabalhador, guarda, 1 animal.
4. **P0 mundo:** barricada/ponte/alavancas/placas/emissores de estado como primitivas;
   subclasses CC0 de ambiente (KayKit/Kenney/kkyqr); 3 Nós como primitivas.
5. **P0 áudio:** downloads CC0 c/ manifesto (passos, martelo/corda, papel, tosse,
   alarmes, UI Kenney) + beds 1/ilha; ducking de Propaganda + legendas.
6. **P0 2D:** cubo-teste de textura 1K (nor_gl/rough linear/tile 3×3); cartazes
   COM/CORP ×3 estados; screenshots mestres.
7. **P1:** variantes Corporação, elenco PNJ completo, retratos, Oficina/armadilha/
   greve completos, ícones originais substituindo interinos, mapa completo, murais,
   vinhetas de ilha, pacotes de loja/press-kit.
8. **P2:** lobby federado/replay (quando a rede existir), cursor próprio, atlas,
   camada musical adaptativa (sob emenda), Quaternius só sob decisão jurídica escrita.

---

## 13. [NV] consolidado (não canonizar sem resolver)

1. Âncora sim: branch atual (5 linhas) × `origin/dev` (3.764) — travar constantes só após reconciliar (§0.1).
2. APIs Bevy 0.20.1 pinada: eventos de clipe, `VisibilityRange` em cena glTF, suporte a fonte variável/TTC, fallback de subsets, sampler/repeat de textura, empacotamento ARM canal a canal.
3. Spikes: `bevy_hanabi` contra pin `=0.20.1`; frame-dump determinístico headless; `bevy_cutscene` port (Bevy 0.19) — não adotar sem auditoria FFmpeg/patentes.
4. Inventário arquivo a arquivo pós-download: tris/tamanho/clipes dos zips Kenney/KayKit/kkyqr/Quaternius; subsets gratuitos exatos (Stylized Nature/Downtown); itens de [KK-BR] indisponível; conteúdo OGA (403) e decal ambientCG específico.
5. Fontes: auditoria glifo a glifo pt-BR/DE; Bebas Neue e manuscrita (licenças); RFN/subset do Noto; zstd/gltfpack (textos de licença).
6. Quaternius CC0×QAL por kit (snapshot jurídico); Mixamo/Unity fora sem licença individual expressa; proves de IA em pacotes recentes (Townsfolk/Gobkit/itch-2026) = decisão editorial do projeto.
7. Áudio: arquivos Sonniss/99Sounds só com ficha arquivo-a-arquivo; bed noturno Floresta BR e bed Delta final = gravar; preço/cláusula Incompetech Standard e Jamendo Licensing **[NV]**; kit do streamer (página por faixa) antes de prometer "stream-safe".
8. UI: shader de varredura cônica de recarga; slugs `[NV-candidato]` de ícones; exceções CC0 no Game-Icons.net; hexagramas Okabe-Ito exatos; AccessKit Linux jogável; abordagem de replay/ping (rede ainda não existe).
9. Vídeo/plataformas: codec de arquivamento master; suporte a CC no player Steam (presumir que não há ⇒ open captions); limites finos Reels/TikTok orgânicos; limiares WCAG de flash.
10. Distribuição: extensão exata das cápsulas Steam nos templates Valve; px de banner/avatar itch, foto Telegram, offline Twitch, Server-Profile Discord, capa LinkedIn (divergente), splash Reels/X/Mastodon.
11. Constantes divergentes a decidir: ponto de coleta (GDD × sim), limiares visuais de dano (barricada/ponte), dimensões físicas "propostas" marcadas [NV] nas tabelas.

## 14. Fontes primárias centrais (verificação 12/12/2026)

- Bevy 0.20.1: `bevy_gltf` (extensões), `bevy_image` (`ImageFormat`), `bevy_audio`
  (`AudioLoader`), `bevy_text` (`FontLoader`), features/`cargo_features.md`,
  exemplos oficiais (atmosphere, fog, animated-mesh, transparency, visibility-range),
  release 0.20 (bevy.org/news/bevy-0-20).
- Khronos/Blender: spec glTF 2.0.1, KTX 2.0, glTF-Validator (Apache-2.0), manual glTF 2.0.
- Licenças: creativecommons.org (CC0/BY/BY-SA deeds), spdx.org, openfontlicense.org,
  reuse.software/spec-3.3, quaternius.com/license (QAL) + /faq, kenney.nl/support,
  poly.pizza/docs/tos, docs.ambientcg.com/license, polyhaven.com/license.
- Áudio/música: freesound.org/help/faq, freemusicarchive.org/License_Guide,
  incompetech.com/music/royalty-free/licenses, commons.wikimedia.org (Licensing +
  Free media resources/Music), musopen.org/faq, 99sounds.org/license,
  sound-effects.bbcrewind.co.uk/licensing, sonniss.com/gdc-bundle-license.
- UI/acessibilidade: w3.org/TR/WCAG22, XAG 101–104 (EN/PT-BR/DE), google/fonts
  (`METADATA.pb`), fontsource.org, game-icons.net/about, lucide (LICENSE ISC),
  kenney.nl/assets/ui-pack + input-prompts.
- Loja/distribuição: partner.steamgames.com/doc/store/{assets,trailer,contentsurvey},
  itch.io/docs/creators, docs.github.com (social preview), support.discord.com,
  support.google.com/youtube, help.twitch.tv, core.telegram.org, developers.facebook.com
  (OG), developer.mozilla.org (favicon/track), presskit.html (MIT).
- Locais: `crates/cliente/Cargo.toml:8`, `crates/cliente/src/main.rs`,
  `assets/fonts/`, `docs/GDD - Insurgência.md` (§§5–14), `docs/governance/font-provenance.md`.

---

*Fim da síntese. Próximo passo sugerido (sem executar aqui): abrir ciclo SDD próprio
para "fundação de assets P0" com as tarefas da §12 e os spikes da §13 — nenhum asset
entra em `assets/` sem linha no manifesto (§11) e snapshot de licença datado.*
