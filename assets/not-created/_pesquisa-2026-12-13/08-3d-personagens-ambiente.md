# 08 — Pesquisa 3D/personagens/ambiente 2026-12-13 (fatias 030–131)

> Subagente de pesquisa 3D/personagens/ambiente. Data: **13/12/2026**.
> Escopo: fatias 030–051 (rig `RI-HUM-01`/`RI-QUA-01`, clipes, props P0 040–051),
> 055–079 (VFX materiais, elenco jogável 070–079), 080–110 (ambiente 080–095,
> props P1 100–110) e 120–131 (variantes Corporação, Súditos/PNJs, fauna,
> acessibilidade). Premissa do coordenador: **0 criados embarcados** nessas
> fatias hoje — ver ressalva de disco na §2, que não muda o veredito "0 finais".
> Base lida antes: `docs/research/2026-12-12-assets-insurgencia.md` §§1–4 e
> 13.4–6 (inventário pós-download, glifos, Quaternius CC0×QAL) e
> `assets/art-direction-brief.md` (low-poly facetado, forma segue função
> material, grupo ≥2, sem aura/magia, paleta por rota).
> Tetos travados: **GLB único sem Draco/meshopt/quantização/textura glTF
> externa; personagem ≤10.000 tris; pacote ≤25 MB; textura ≤2048²** (síntese
> §0.3/§11.3). Nenhum zip/modelo foi baixado nesta pesquisa; só páginas dos
> detentores ao vivo + ferramentas locais.

Rótulos: **[EV]** verificado ao vivo na página do detentor (ou comando local)
em 13/12/2026, com URL; **[NV]** não verificado — não usar como fato.
Onde a página não declara formato/tris por arquivo, fica **[NV auditoria]**
até download próprio + `glTF-Validator` + manifesto (§11.2 da síntese).

---

## 1. Ferramentas locais [EV local — 13/12/2026]

Comando executado nesta sessão:

```bash
command -v blender inkscape   # → /usr/bin/blender  e  /usr/bin/inkscape
blender --version             # → Blender 5.2.4 LTS (build date: 2026-11-15)
inkscape --version            # → Inkscape 1.4.4 (2026-05-05)
```

- **Blender 5.2.4 LTS presente** em `/usr/bin/blender` **[EV local]** — diverge
  da auditoria de 12/12, onde `command -v blender` era vazio e 030–035, 100–110
  estavam BLOQUEADO por ausência da ferramenta (`030-051…:25-28`,
  `080-110…:32`). A ferramenta desbloqueia autoria/retarget; **não** cria asset
  sozinha: rigs/modelos continuam não criados (§2).
- **Inkscape 1.4.4 presente** **[EV local]** — destrava templates vetoriais
  (cartazes/marcadores), fora do escopo 3D desta fatia.

## 2. Estoque local das fatias 030–131 — ressalva à premissa "0 embarcados"

Premissa do coordenador: 0 criados embarcados em 030–131. Auditorias de 12/12:
030–051 = 0 CRIADO / 78 NAO-CRIADO / 46 BLOQUEADO (133 linhas);
055–079 = 0 em `assets/`; 080–110 = 0 finais (211 entradas); 120–131 = 0/103.

Verificação de disco em 13/12/2026 **[EV local]** encontra, porém, arquivos
posteriores às auditorias (datados 12/12/2026 17:50–18:17, diretório inteiro
`??` untracked no git):

```bash
find assets -iname '*.glb' -o -iname '*.gltf' -o -iname '*.blend' | wc -l   # → 31
# 24 em assets/modulos/insurgencia-vanilla/mapas/ (barricada×3 estados, ponte×5,
#   alavanca×6 peças, placa_sincronia×4, no_controle_central, marcador_ilha_
#   obelisco, ponto_coleta_caixote, arvore_tropical_lowpoly, rocha_costeira_lowpoly)
# 7 em assets/modulos/insurgencia-vanilla/personagens/ (agitador, artesao,
#   campones, guerreiro, intelectual, pnj_defensor_milicia, sudito_trabalhador)
# tamanhos: 988 B – 42.464 B; todos os 7 de personagem com exatamente 42.464 B
md5sum personagens/*.glb
#   guerreiro.glb == pnj_defensor_milicia.glb (722fe2c1…)
#   campones.glb  == sudito_trabalhador.glb  (76f7f94f…)
```

Leitura honesta: são **GLBs-objeto de 12/12 à noite, fora das auditorias da
manhã, ainda untracked e sem prova de rig/estado final** — dois pares de
personagens são cópias byte-idênticas, logo não são as silhuetas distintas
das funções (070–075/076) nem o rig `RI-HUM-01` (030). Não contam como
"criado embarcado/final" (sem validação de skin, tris declarados, manifesto
de proveniência de terceiro ou integração no cliente, que não carrega glTF).
**Veredito mantido: 0 finais embarcados; existem 31 placeholders untracked
a auditar antes de qualquer contagem.** Quem integra deve inventariar esses
31 arquivo a arquivo (tris, rig presente/ausente, hash) em sessão própria.

## 3. Detentores verificados ao vivo — 13/12/2026

### 3.1 Kenney — CC0 (página de cada kit)

Página geral de suporte **[EV]**: “all game assets … are public domain
licensed (CC0)”, atribuição não exigida —
https://kenney.nl/support (acesso 13/12/2026). Cada kit abaixo exibe o selo
“CC0 License” na própria página:

| Kit | URL do detentor | Contagem/declaração na página [EV] | Uso p/ Insurgência |
|---|---|---|---|
| Nature Kit | https://kenney.nl/assets/nature-kit | 330 assets, CC0, tags nature/tree/rock/foliage | 081 talude, 084 vegetação, 085 rochas, 095 dressing |
| City Kit (Industrial) | https://kenney.nl/assets/city-kit-industrial | 40 assets, CC0, tags city/building/factory/warehouse; v2.0 31/08/2026 | 088 galpões/fábrica/chaminés/silos |
| Train Kit | https://kenney.nl/assets/train-kit | 100 assets, CC0, trilhos/passagem de nível | 088 trilhos, estaçãozinha |
| Watercraft Kit | https://kenney.nl/assets/watercraft-kit | 45 assets, CC0, barcos/navios | 090 canoa/pesca; casco-base p/ **barca (107) só como gabarito** — ver §5 |

Observações: (i) o slug correto é `city-kit-industrial`; a forma adivinhada
`city-industrial` retorna 404 — sempre abrir a URL da página, nunca montar
slug de memória **[EV 13/12]**. (ii) A página do kit **não lista formatos nem
tris por arquivo** — presença de `.glb` dentro do zip, nomes internos e
contagem de tris por modelo seguem **[NV auditoria pós-download]** (§13.4 da
síntese), igual em 12/12. (iii) Kits vizinhos úteis, mesmos moldes CC0:
Factory Kit (140, esteira/conveyor) e Survival Kit (80, animado) —
https://kenney.nl/assets/factory-kit e /survival-kit **[EV 13/12]**;
servem de linguagem p/ 101 (máquinas da Greve), não de malha pronta.

### 3.2 KayKit (Kay Lousberg) — CC0 no itch; GitHub espelha pacotes antigos

| Pacote | URL do detentor | Declaração [EV 13/12/2026] |
|---|---|---|
| Forest Nature Pack (FREE) | https://kaylousberg.itch.io/kaykit-forest | “Free for personal and commercial use, no attribution required. (CC0 Licensed)”; rodapé itch “Creative Commons Zero v1.0 Universal”; FREE = 100+ modelos, **6,1 MB**; EXTRA (US$ 9,99+, terreno modular + 8 cores) e SOURCE (US$ 14,99+, `.blend`) pagos na mesma página. Arquivos `.FBX`, `.GLTF`, `.OBJ`; atlas 1024² redutível a 128² |
| Character Animations (FREE 1.1) | https://kaylousberg.itch.io/kaykit-character-animations | **161 animações humanoides** (página itch atual), Rig_Medium + Rig_Large, categorias General/Movement/Melee/Ranged/Simulation/Special/**Tool** (digging, lockpicking, hammering, generic working…); “Free … (CC0 Licensed)”; `.FBX`, `.GLTF`; download FREE **14 MB**; `.blend` SOURCE US$ 14,99 |
| GitHub (organização) | https://github.com/KayKit-Game-Assets | Repositórios por pacote (Adventurers, Skeletons, Dungeon, City Builder Bits, Medieval Hexagon, Prototype Bits…) com `LICENSE.txt` CC0 e pastas `fbx/`+`gltf/` nos pacotes espelhados **[EV 13/12]** — ex.: `KayKit-Character-Pack-Adventures-1.0` (4 personagens, 75 animações, CC0) |

Consequências p/ 030–033/070–078: a biblioteca de clipes de trabalho
(`tool_work/dig/chop/holding/interact/hit/block/sit/wave`) existe CC0 e é
retargetável em princípio — a própria página avisa que animações foram feitas
para os rigs KayKit e “*might not look good on other characters*”**[EV]**.
Retarget Rig_Medium/Large → **`RI-HUM-01` original continua exigindo Blender
(agora presente, §1) + spike de importação animada**; nada disso está criado.
O site kaylousberg.com ainda diz “133 animações”**[EV]** — página stale vs.
itch (161); vale o itch do download, registrado como divergência (§8).

### 3.3 kkyqr — CC0, GLB declarados, tetos por modelo declarados

| Kit | URL | Declaração [EV 13/12/2026] |
|---|---|---|
| Low Poly City Kit | https://kkyqr.itch.io/low-poly-city-kit | **207 modelos GLB** (glTF 2.0 binário, 1/modelo), **≤1.500 tri, ≤150 KB/modelo**, CC0 1.0, sem textura/UV (1 material PBR/cor), Y-up frente −Z, grade 1 lote = 2×2; zip 7,3 MB; inclui delegacia, fábrica 2×2, caixa-d'água elevada, estação de filtros, pontes de concreto/madeira (tile), trilho reto/curvo, palafitas, porto, feira, mobiliário 21, vegetação BR (araucária, ipê, buriti), beira-rio 6 (canoa, barco de pesca, trapiche, capivara) |
| Nature & Countryside (ex-Scitizia Nature 64) | https://kkyqr.itch.io/nature-countryside-low-poly-3d-models | **65 modelos GLB** (renomeado; +8 de paisagem brasileira: araucária, buriti, embaúba, cupinzeiro, arenito, cachoeira, lagoa c/ trapiche, cerca), **12–4.650 tri (média 727, maioria <200)**, 3,1–606,9 KB, CC0 1.0; 11 árvores, arbustos/juncos/rochas, **pontes: concreto 28 m, madeira 20 m, pedra em arco (sem o piso da pista — só convés/pilares/encontros)**, **barragem 36 m c/ casa de controle**, muro de contenção 6 m, trilho 6,2 m, cata-vento com pás separadas, poste de palafita |

Ambos: download gratuito, CC0 sem crédito obrigatório **[EV]**. Tetos
declarados cabem nos limites de Insurgência (A-Veg ≤800, C-Mod ≤2.500)
**por modelo**, mas tris/tamanho reais por arquivo seguem **[NV]** até
abrir `catalogo.json`/Validator — não baixar por esta pesquisa.
Nota de escala: City usa escala “toy” de lote 2×2 — normalização lote→metros
é passo obrigatório antes de embarcar (081/087/088) **[NV fator]**.

### 3.4 Quaternius — licença **por kit**: CC0 **ou** QAL

- FAQ do detentor **[EV]**: “each kit uses either CC0 or the QAL License.
  The only difference is that QAL does not allow direct reselling”; licença
  de cada kit está no painel lateral da página do kit e num `.txt` no
  download — https://quaternius.com/faq.html (13/12/2026).
- QAL v1.0 **[EV]**: uso incorporado a produto (inclusive comercial, sem
  crédito) permitido; **vedado** revender/redistribuir os assets em si,
  sozinhos ou empacotados, mesmo modificados —
  https://quaternius.com/license.html (13/12/2026). Logo: **QAL não entra
  num pacote FOSS de assets redistribuível** (síntese §0.4 mantida).
- Exemplo CC0 com teto estourado **[EV]**:
  *Universal Base Characters* (CC0, `.FBX/.glTF`, rig humanoide) —
  “**Average 13k triangle count**” — https://quaternius.com/packs/universalbasecharacters.html .
  **13k médios > teto de 10k/personagem: não usar como estão** (só decimação
  + decisão jurídica escrita, se um dia forem usados — síntese §2.1).
- Exemplo QAL **[EV]**: *Characters — Fantasy Races* (12 modelos, novel/2026,
  selo QAL na página) — https://quaternius.com/packs/charactersfantasyraces.html .
  Fora do pacote público; no máximo referência de proporção fora de `assets/`.

Regra operacional (inalterada de 12/12, agora com FAQ ao vivo): snapshot
datado da página + `.txt` do download **por kit** no manifesto; kit sem
snapshot = **[NV]** e não embarca.

### 3.5 Poly Pizza — licença **por modelo**; busca por categoria

- Termos **[EV]**: ao baixar, o usuário adere à licença Creative Commons
  aplicável **no momento do download**; **proibido** scraping/mineração e
  uso para treino de IA sem permissão escrita —
  https://poly.pizza/docs/tos (13/12/2026). Ou seja: curadoria manual
  modelo a modelo, nunca raspagem em lote.
- Buscas ao vivo (filtro de licença exigido a cada modelo — listagem mistura
  “paid picks” da Unity Asset Store, ignorar) **[EV 13/12]**:
  - `pine tree` (pinheiro): 300 resultados — https://poly.pizza/search/pine%20tree
  - `bridge` (ponte): 67 resultados — https://poly.pizza/search/bridge
  - `barricade` (barricada): 87 resultados — https://poly.pizza/search/barricade
- Exemplo de página individual **[EV]**: “Pine Trees”, de Quaternius,
  FBX/GLTF, **Public Domain (CC0)** —
  https://poly.pizza/m/oYtDty0fR6 (13/12/2026).
- Na listagem, a licença **não** aparece por item — só abrindo a página do
  modelo (CC0 × CC BY × outra, com atribuição no caso CC BY) **[NV por
  modelo até abrir]**. Usos pretendidos: 084 pinheiro/conífera, 092 ponte
  definitiva, e barricada (040) **só como referência** — a barricada jogável
  é original com 3 estados (§5), nunca um modelo de busca pronto.

### 3.6 Texturas CC0 — conjuntos completos diffuse/normalGL/roughness

- **ambientCG [EV]**: todos os assets CC0 1.0; arquivos brutos podem ir ao
  jogo — https://docs.ambientcg.com/license (13/12/2026). Página-exemplo
  *Concrete 037*: zips PBR por resolução/formato (1K-JPG 10 MB … 16K-PNG),
  2021-09-12, fotogrametria — https://ambientcg.com/a/Concrete037 .
- **Poly Haven [EV]**: HDRI/texturas/modelos todos CC0, redistribuíveis em
  produto — https://polyhaven.com/license (13/12/2026). Página-exemplo
  *Concrete*: conjunto com **Diffuse, Normal (GL) `nor_gl`, Normal (DX),
  Rough**, AO, ARM, Bump, Displacement, Spec; descidas 1K–8K em
  jpg/png/exr + Blend/glTF — https://polyhaven.com/a/concrete .

Uso correto (brief §4 + síntese §8.1): baixar **só o subconjunto**
`diffuse + nor_gl (linear, ≠sRGB) + roughness` em **512–1024²**, dessaturado
para os tokens da paleta; 4K/8K (69–126 MB por material) **nunca** embarca.
Concreto Cidade, ferrugem/chapa Industrial, tábuas, lama Delta = P0
candidatos; água/gesso/grama = P1. Sem download nesta pesquisa: quais
materiais exatos (ids) entram segue **[NV]** até curadoria com hash.

### 3.7 Blender manual glTF — exportar **sem** Draco

Manual 5.2 LTS **[EV]**: https://docs.blender.org/manual/en/5.2/addons/scene_gltf2.html
(13/12/2026).

- Formato **glTF Binary (`.glb`)** = arquivo único com malha/materiais/
  texturas; `+Y Up` ligado por padrão (convenção glTF).
- **Draco é um painel opcional** (“Data → Draco Compression”, extensão
  `KHR_draco_mesh_compression`; nível 6 padrão) e **meshopt idem**
  (5.2) — para o pin Bevy 0.20.1, **ambos ficam desligados**; idem
  quantização/câmeras/luzes pontuais salvo decisão contrária registrada.
- Imagens em glTF exigem **PNG ou JPEG**; o addon converte outros formatos
  automaticamente (custo de tempo) — manter masters PNG e exportar embutido.
- `Apply Modifiers` desligado por padrão: para GLB final, ligar (ou aplicar
  antes) e conferir contagem de tris **no arquivo exportado** (quads→tris e
  costuras de UV/flat-shading elevam vértices) — teto de personagem ≤10k
  vale no GLB, não no `.blend`.

Checklist mínimo de exportação Insurgência: `.glb` + Y-up + Draco/meshopt
off + imagens PNG/JPEG ≤2048² embutidas + skins (≤4 influências) quando
houver + nomes ASCII estáveis de ossos/clipes (`idle`, `walk`, …).

## 4. Mapeamento fatia × fonte (o que baixar/auditar vs. gerar)

| Fatia | Caminho primário | Fonte/evento [EV 13/12] |
|---|---|---|
| 030 `RI-HUM-01` + 033 clipes originais + 070–078 elenco | **GERAR original** (rig+silhuetas), retargetar clipes comuns de KayKit | §5; KayKit Character Animations CC0 **[EV]**; Quaternius Base 13k **excluído como base** **[EV]** |
| 031 biblioteca comum, 032 `RI-QUA-01` | Gerar rigs; clipes `idle…block` por retarget | KayKit **[EV]**; quadrúpede sem fonte pronta |
| 040–051 props P0 (barricada, ponte, armadilha, alavancas, placas, coleta, bandeiras, Nós) | **GERAR original** por estados (malhas separadas); CC0 só de linguagem | §5; Poly Pizza/Kenney = referência por modelo **[EV busca]** |
| 055–066 VFX | Código/spike `bevy_hanabi` ou CPU; zero download 3D novo | fora do escopo de kit; coerente c/ brief (sem magia) |
| 080–086 ilhas/talude/águas/céu/vegetação/pedras | Código (080/082/083) + **download CC0 auditado** (081/084/085) | Kenney Nature **[EV]**, KayKit FREE **[EV]**, kkyqr Nature **[EV]**; tetos A-Veg/B-Rocha por modelo **[NV pós-download]** |
| 087–088 Cidade/Industrial | **Download CC0 auditado** + fábrica hero original | kkyqr City 207 **[EV]**, Kenney Industrial 40 **[EV]**, Train 100 **[EV]**; escala lote→metros **[NV]** |
| 089 mangue, 102–105 aqueduto, 107 barca | **GERAR original obrigatório** | §5 (nenhum kit enumera o item) |
| 090–092 palafitas/embarcações, dique, pontes definitivas | Download CC0 auditado (subitens lacuna = gerar) | kkyqr City beira-rio + Nature (barragem 36 m, pontes) **[EV]**; comporta = gerar |
| 093 Ilha Central (anel+3 encaixes+degraus; Sede intacta) | Anel **GERAR**; Sede = CC0 adaptada | §5; Kenney Commercial/kkyqr prefeitura **[EV páginas]** só p/ Sede |
| 094 nuvens/HDRI | Nuvens **GERAR**; HDRI CC0 derivado ≤1024² | Poly Haven CC0 **[EV licença]**; seleção específica **[NV]** |
| 100–110 (oficina, máquinas Greve, carroça, marco, linha de defesa, andaime) | **GERAR original** (primitivas/script/Blender); Kenney Factory/oficinas = linguagem | Blender presente facilita, mas nada criado **[EV §1/§2]** |
| 120–131 variantes Corp./Súditos/PNJs/fauna/acessibilidade | Sobre `RI-HUM-01`/`RI-QUA-01` gerados; corpos CC0 de terceiros **fora** como base final | Quaternius (13k/QAL) **[EV]**; Kenney Mini/Blocky = referência de diversidade (síntese §2.1), inventário **[NV]** |

Tetos por categoria (síntese §1/§2): vegetação ≤800 tri, rocha ≤400,
módulo urbano ≤2.500 (kkyqr ≤1.500 declarado **[EV]**), herói ≤4.000,
personagem ≤10.000 (corpo+roupa-alvo 4.000–6.500). Qualquer modelo de kit
acima do teto da sua categoria = decimação registrada (nova hash/edição)
ou descarte — nunca embarcar por “parece low-poly”.

## 5. Confirmados GERAR — nenhum kit pesquisado cobre o item

Reconfirmado em 13/12/2026 por enumeração das páginas acima (não por
ausência de busca): o **conteúdo declarado** de Kenney Nature/Industrial/
Train/Watercraft, KayKit Forest FREE, kkyqr City/Nature e os resultados de
Poly Pizza/pinheiro-ponte-barricada **não enumera** nenhum dos itens abaixo.
Logo, download não resolve; são **geração original** (Blender 5.2.4 local
ou script→GLB, precedente spike `tools/spike-gltf/gen_boneco.py`):

1. **Aqueduto completo (102–105)** — canal elevado com arcos/pilares em 4
   estados (vazio→bomba→filtro→completo), bomba de madeira com braço
   pivotado, filtro de carvão, roda d'água Ø1,9 m/8 pás. kkyqr tem
   “estação de filtros/caixa-d'água” funcionais, não esta estrutura nem
   seus sockets co-desenhados `socket_bomba/filtro/roda` **[EV enumeração]**.
2. **Mangue-vermelho (089)** — adultos/jovem com raízes-zanca,
   pneumatofóros, propágulos, ninfeia, capim-de-brejo. Nenhuma das listas
   de árvores/vegetação acima cita mangue **[EV enumeração]**.
3. **3 Nós da Ilha Central (049/093)** — Nó de Produção, Nó de Comunicação
   (torre treliça+antena+painel), Nó de Segurança (blindado+painel+grade),
   sobre anel-base de gesso com 3 encaixes. Nenhum kit declara “Nós” com
   esses estados (íntegro/inativo/convertido) **[EV enumeração]**.
   O GLB untracked `no_controle_central.glb` (12/12) é placeholder (§2),
   não estes três Nós.
4. **Barca de carga/travessia do Delta (107)** — casco chato com toldo,
   vazia/cheia/encalhada, sem tema pirata/mastro. Kenney Watercraft e
   kkyqr beira-rio têm canoa/barco de pesca, não barca de carga com toldo
   separável **[EV enumeração]**; casco Kenney só como gabarito auditado.
5. **Rig `RI-HUM-01` original (030)** — esqueleto único (21–25 ossos,
   sockets `Tool_L/R, Back, Belt_L/R, Headwear`, ≤4 influências, in-place,
   nomes ASCII) para 6 funções+Súditos+PNJs. KayKit/Quaternius/Kenney
   rigs são **deles**, com outra hierarquia/proporção — referência e fonte
   de clipes retargetáveis, nunca o rig canônico do projeto **[EV §3.2/3.4]**.
   (Idem `RI-QUA-01` quadrúpede de 032/078/127: gerar.)

Derivados que seguem a mesma regra (já gerados por desenho nos briefings):
barricada/ponte-provisória/armadilha/alavancas/placas em estados trocados
por malha (040–051), máquina da Greve 3-estados (101), carroça (106),
marco de rota (108), linha de defesa (109), comporta (091), fábrica hero
(088) e nuvens (094). Para estes, CC0 de kit é **linguagem/gabarito**,
registrado como edição no manifesto quando uma peça for de fato adaptada.

## 6. Personagens/fauna — limites revalidados

- **Quaternius como base de corpo: fora** — base CC0 média 13k tri excede
  o teto **[EV]**; kits QAL vedam redistribuição como assets **[EV]**.
  Restam referência de silhueta fora de `assets/` e, no máximo, clipes sob
  decisão jurídica escrita por kit (não recomendada no P0).
- **KayKit como base de clipe: sim, com retarget** — Rig_Medium/Large →
  `RI-HUM-01`, validado no spike 004 (ainda **[NV execução]**); clipes
  específicos do jogo (`cough_recoil`, `stumble_back`, `collect_channel`,
  `leaflet_*`, `talk/negotiate`) são **originais** (033).
- **Fauna (078/127/128)**: rig quadrúpede próprio; espécies do GDD não
  nomeadas — etiqueta **[HIPÓTESE]** no manifesto, modelo original
  800–2.500 tri, morte=fuga/fade sem gore (síntese §2.5).
- **Representação (120–131)**: variação corporal ortogonal à função
  (brief §5/GDD §13.5); nenhuma revisão por asset existe ainda — tudo
  **[NV]** até modelo+screenshot 3/4 por item.

## 7. [NV] pendentes (não canonizar)

1. Inventário arquivo-a-arquivo pós-download de **todos** os kits acima:
   formato real no zip (GLB×FBX×GLTF), tris, bytes, clipes por nome —
   Kenney em especial não declara formato na página **[EV ausência]**.
2. Os 31 GLBs untracked de §2: rig presente?, tris por arquivo, duplicatas
   além das duas já medidas, entrada (ou não) no `manifest.json`.
3. Retarget KayKit→`RI-HUM-01` no Blender 5.2.4 + importação animada/
   `VisibilityRange`/eventos de clipe na Bevy `=0.20.1` pinada (spike 004).
4. Fator lote→metros kkyqr City; eixo frente **−Z (City)** × **+Z (Nature)**
   — normalização por modelo obrigatória **[EV páginas]**.
5. Poly Pizza: licença/artista/tris **por modelo** pretendido (pinheiro,
   ponte, barricada-referência) — listagem não basta **[EV §3.5]**.
6. Texturas: ids finais ambientCG/Poly Haven e costura seam/dessaturação
   para a paleta do brief; loader/sampler na 0.20.1 pinada.
7. Quaternius CC0×QAL **por kit pretendido** + snapshot datado; qualquer
   kit novo de 2026 (ex.: Fantasy Races QAL) entra só com essa ficha.

## 8. Divergências vs. pesquisa/auditorias de 12/12/2026

1. **Blender: ausente (12/12) → presente 5.2.4 LTS + Inkscape 1.4.4 (13/12)**
   **[EV local §1]**. Desbloqueia ferramenta para 030–035/100–110, mas
   nenhum rig/modelo final foi criado por isso; status de conteúdo segue
   0 finais. Alinha com o manual **5.2** (Draco+meshopt opcionais) em vez
   do “latest/5.3” citado nas auditorias.
2. **31 GLBs untracked em `assets/modulos/insurgencia-vanilla/`** datados
   12/12 17:50–18:17, **posteriores** às auditorias que registravam 0 GLB em
   `assets/` **[EV local §2]**. Premissa “0 embarcados” só se mantém se
   lida como “0 finais validados/integrados” — literalmente, há arquivos.
   Pares idênticos por md5 (guerreiro=defensor, camponês=súdito) provam
   placeholder, não elenco.
3. **kkyqr Nature renomeado**: “Scitizia Nature 64” (57 modelos) →
   **Nature & Countryside Low Poly 3D Models (65 modelos, +8 paisagem BR)**,
   com devlogs de 13/12 (“New name…”, “8 new Brazilian landscape models”)
   **[EV página 13/12]**. Citar sempre o nome novo + contagem 65; o repo
   GitHub espelho antigo (`kayquer/scitizia-natureza-64`) ficou stale.
4. **Kenney City Kit (Industrial) atualizado**: página atual mostra
   **40 assets, v2.0 em 31/08/2026** (feed do detentor) **[EV]** — contagens
   de 12/12 (“40”) coincidem, mas versão/ano mudaram sob a mesma URL;
   snapshot de licença+versão por download continua obrigatório. Slug
   adivinhado `city-industrial` = 404 **[EV]** (erro só desta sessão).
5. **KayKit Character Animations: 161 animações/Free 1.1 14 MB no itch**
   **[EV]** vs. 133 no site kaylousberg.com e listas antigas — vale o itch.
   Registra-se ainda a nota do detentor de que Rig_Large tem menos
   clipes e que retarget p/ outros rigs “might not look good” **[EV]**.
6. **Quaternius (“todos CC0” em fontes de 12/12 via terceiros) → posição
   oficial por kit**: FAQ vigente “CC0 **or QAL**, por kit, no painel da
   página e no `.txt`” **[EV]**; exemplo QAL novo (Fantasy Races, 2026)
   convive com CC0 (Universal Base, 13k tri) **[EV]**. A regra “snapshot
   por kit” da síntese §0.4 sai reforçada; qualquer afirmação genérica
   “Quaternius é CC0” está **superada**.
7. **Poly Pizza ao vivo em 13/12 mistura anúncios pagos (Unity Asset
   Store) nas buscas** **[EV]** — resultados brutos (300/67/87) não são
   contagem de modelos utilizáveis; sem abrir cada página, licença segue
   **[NV]**. Termos reforçam banimento de scraping/treino de IA **[EV]**.
8. **ambientCG/Poly Haven: sem mudança de licença** (CC0 reafirmado **[EV]**);
   novidade operacional é só a confirmação arquivo-a-arquivo do conjunto
   `diffuse/nor_gl/rough` (+AO/ARM/Displacement) nas páginas-exemplo, com
   tamanhos que **impõem** a descida para 512–1024² (§3.6).

## 9. Fontes primárias (acesso 13/12/2026)

- Kenney: https://kenney.nl/support · /assets/nature-kit ·
  /assets/city-kit-industrial · /assets/train-kit · /assets/watercraft-kit ·
  /assets/factory-kit · /assets/survival-kit
- KayKit: https://kaylousberg.itch.io/kaykit-forest ·
  https://kaylousberg.itch.io/kaykit-character-animations ·
  https://github.com/KayKit-Game-Assets · (stale: https://kaylousberg.com/game-assets/character-animations)
- kkyqr: https://kkyqr.itch.io/low-poly-city-kit ·
  https://kkyqr.itch.io/nature-countryside-low-poly-3d-models ·
  https://github.com/kayquer/kit-cidade-lowpoly
- Quaternius: https://quaternius.com/license.html · /faq.html ·
  /packs/universalbasecharacters.html · /packs/charactersfantasyraces.html
- Poly Pizza: https://poly.pizza/docs/tos · /search/pine%20tree · /search/bridge ·
  /search/barricade · /m/oYtDty0fR6
- Texturas: https://docs.ambientcg.com/license · https://ambientcg.com/a/Concrete037 ·
  https://polyhaven.com/license · https://polyhaven.com/a/concrete
- Blender: https://docs.blender.org/manual/en/5.2/addons/scene_gltf2.html
- Locais: `assets/not-created/030-051|055-079|080-110|120-131__*.md`,
  `assets/modulos/insurgencia-vanilla/` (31 GLBs, §2),
  `docs/research/2026-12-12-assets-insurgencia.md` §§1–4, 13.4–6,
  `assets/art-direction-brief.md`.

*Fim. Nenhum modelo/textura foi baixado e nenhum outro arquivo foi editado
por esta pesquisa. Próximo passo (sessão própria, com download autorizado):
auditoria arquivo-a-arquivo dos subconjuntos §4 + inventário dos 31 GLBs
de §2, antes de gerar qualquer original da §5.*
