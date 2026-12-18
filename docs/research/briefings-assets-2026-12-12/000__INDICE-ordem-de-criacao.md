# 000 — Índice: ordem de criação dos assets do Insurgência

> Data: 12/12/2026 · Base: `../2026-12-12-assets-insurgencia.md` (síntese) ·
> Template: `_TEMPLATE-briefing.md`. **205 briefings** escritos por 20 subagentes
> executores em faixas disjuntas, cada um com pesquisa web ao vivo em fontes primárias
> nos idiomas do domínio. Auditoria do coordenador (script sobre o diretório):
> **205/205 presentes, 0 faltantes, 0 extras, 0 duplicados; todos com cabeçalho +
> §§1–9 do template** [EV local]. Este índice é o `000` reservado: a ordem de
> criação está **no nome de cada arquivo** (`NNN__slug-pt-br.md`).

## Como ler a numeração

O número é a **posição na fila de criação**, calculada por: (1) dependência —
bloqueador antes do bloqueado; (2) prioridade P0 > P1 > P2; (3) impacto de
legibilidade no jogador; (4) risco jurídico/técnico decidido cedo; (5) esforço
dentro da mesma onda. Números são **ondas paralelizáveis**, não calendário serial:
feitas as fundações (001–009), as frentes 010+, 030+, 040+, 080+ e 140+ andam em
trilhas simultâneas. Cada briefing carrega seu próprio `depende/bloqueia` no
cabeçalho — esta tabela é a vista consolidada.

| Bloco | Onda | Qtd |
|---|---|---:|
| 001–009 | Identidade + fundações técnicas (brief, logo, manifesto, 4 spikes, favicon/ícone) | 9 |
| 010–024 | Fontes, tokens de UI, HUD P0, ícones, prompts, legendas-esqueleto | 15 |
| 030–035 | Rig RI-HUM-01/RI-QUA-01, biblioteca de animações, spike facial | 6 |
| 040–051 | Props P0 hoje sem visual no cliente (barricada…bandeiras) | 12 |
| 055–066 | VFX materiais | 12 |
| 070–079 | Funções jogáveis, Súdito-trabalhador, guarda, animal-ameaça, turnarounds | 10 |
| 080–095 | Ambiente: transversal/Superior (080–086), Central/Delta/Ilha (087–094), dressing (095) | 16 |
| 100–110 | Props P1 completos (oficina, máquinas, aqueduto, caravana, barca…) | 11 |
| 120–131 | Variantes Corporação, PNJs, fauna ambiente, acessibilidade corporal | 12 |
| 140–157 | Áudio SFX, vozes, beds por ilha, mapa de legendas, loudness | 18 |
| 160–166 | Música: stems/contextos, pulso (**com gate**), encomendas, kit streamer | 7 |
| 170–177 | Texturas PBR e decals | 8 |
| 178–189 | Cartazes, placas, murais, key art, concepts, retratos, masters sociais | 12 |
| 200–206 | Componentes de UI restantes (vitais, minimapa, loja, mapa…) | 7 |
| 207–218 | Telas completas (título…touch opcional) | 12 |
| 220–239 | Vídeo/motion (220–228 in-engine · 229–239 entregáveis externos) | 20 |
| 240–254 | Distribuição: masters, Steam, itch, GitHub, comunidade, press kit | 15 |
| 255–257 | Auditoria final de pacote, revisão anual de licenças, correção de créditos | 3 |

## Árvore de dependências (cadeias críticas)

```text
001 brief-direcao ─┬─ 002 logo ─┬─ 008 favicon · 009 ícone app
                   │            └─ 183/188/240-254 (identidade derivada)
003 manifesto/QA ──┼─ 004 spike glTF/rig ── 030 RI-HUM-01 ─┬─ 031 biblioteca ─┬─ 070-075 funções ─┬─ 079 turnarounds → 186 retratos
                   │            │                            │                 └─ 120 variantes ─┬─ 123 policial · 125 elite
                   │            └─ 034 retarget · 033 clipes originais (gás/coleta/panfleto/fala)
                   ├─ 005 spike partículas ── 055-066 VFX (dependem também de 040-051/070-077)
                   ├─ 006 spike captura ───── 220 capturas ─┬─ 221-228 sequências in-engine
                   │                                        └─ 229 trailer ─ 230-239 ─ 240-254 loja
                   └─ 007 spike textura/fonte ─┬─ 010-024 UI/HUD/ícones (014 ← 019; 015 ← 011+019)
                                               └─ 170-177 texturas
001+003 ── 040-051 props P0 ── 044 marcador ── 049 Nós ── 051 bandeiras
080 terreno ─┬─ 081 talude ── 082 águas · 084 vegetação · 085 pedras
             └─ 087-094 ilhas completas · 095 dressing (anti-confusão com 040-051)
102 aqueduto-canal ── 103 bomba ── 104 filtro ── 105 roda   (ordem do desafio)
140 manifesto áudio ── 141-149 SFX ── 150-151 vozes ── 152-155 beds ── 157 mix
156 mapa de legendas ══► alimenta 022 (esqueleto de legendas) ══► telas 207-218
160 stems/contextos ── GATE (emenda GDD §13.4) ──► 161 pulso · 162 tensão · 163 pulso final
002+183+220 ── 240 masters ── 241-254 distribuição ── 254 checklist ── 255 auditoria final
```

Portas explícitas: **161–163 só produzem após** emenda ao GDD §13.4 ou aceitação
como módulo pós-MVP desligável; **214/215/217** (lobby/replay/chat) só após rede
real (Lightyear ainda fora do Cargo); **257** (correção de `COPYRIGHT.txt`)
desbloqueia a auditoria `255`.

## Correções à síntese descobertas nesta rodada (valem sobre o documento anterior)

1. **Bebas Neue = OFL [EV]** via `METADATA.pb` do repo `google/fonts` (era `[NV]` na
   síntese §8.2; a auditoria de glifos continua `[NV]`).
2. **`bevy_window` 0.20.1 não tem campo de ícone** na struct `Window` → `009` vira
   spike de mecanismo (Windows/Linux/.icns), sem promessa de suporte pronto.
3. **YouTube/Twitch nesta rodada:** a ajuda oficial retornou 404/JS — `247`/`248`
   marcam as dimensões como `[NV]` p/ revalidar no painel, **prevalecendo sobre**
   as tabelas da síntese §10 para esses dois canais.
4. **Townsfolk:** policial só no tier Full pago, pacote declarado como feito por IA
   e testado em Godot 4.7 — `123` exige decisão editorial + spike no Bevy `[NV]`.
5. **kkyqr City/Scitizia exibem AI disclosure** nas páginas — decisão editorial
   pendente registrada em `087–094` (não é verificação de licença).
6. **Divergências GDD×sim reconciliadas** em `042` (guardas +2 ausentes no sim),
   `043` (sem struct de placa), `044` (6 estados × `controlada: bool`), `045–048`
   (coleta: 18 pts/3un-6s/4m/30PV/60s × 1pt/5un-3s/1m/20s/sem PV; **Ouro não é ponto
   de coleta em nenhum dos dois** — `048` é especulativo P1).
7. **KayKit Forest:** terreno modular é tier EXTRA pago (fora); só o FREE CC0 entra.

## [NV] consolidado (não canonizar sem resolver)

Spikes `004–007` (APIs do pin `=0.20.1`: eventos de clipe, VisibilityRange em cena
glTF, Hanabi, dump headless, sampler/repeat, fonte variável/TTC); inventário
arquivo a arquivo dos zips (Kenney/KayKit/kkyqr/Quaternius — tris, clipes, subsets
gratuitos); auditoria de glifos pt-BR/DE e RFN/subsets; slugs de ícones não
confirmados na página (18/24 candidatos interinos do `019`); Quaternius por kit
(CC0×QAL jurídico) e provedores com IA recente (Townsfolk/Gobkit/itch-2026) como
decisão editorial; preços Jamendo/Incompetech Standard; repertório sagrado e
enquadramento ECAD (consulta a detentores); dimensões de plataforma sem número
oficial (banner itch, foto estática Telegram, offline Twitch, Server-Profile
Discord); constantes GDD×sim da lista acima.

## Lista ordenada completa (205)

### 001–009 — Identidade e fundações
- [001__brief-direcao-de-arte.md](001__brief-direcao-de-arte.md) — Brief de direção de arte (trava fundadora) · P0
- [002__logo-marca-lockups.md](002__logo-marca-lockups.md) — Logo e marca (símbolo geométrico + lockups) · P0
- [003__manifesto-pipeline-qa.md](003__manifesto-pipeline-qa.md) — Manifesto de pacote, pipeline e QA fail-closed · P0
- [004__spike-gltf-animacao-rig.md](004__spike-gltf-animacao-rig.md) — Spike: glTF + animação/rig no Bevy 0.20.1 · P0
- [005__spike-particulas-hanabi.md](005__spike-particulas-hanabi.md) — Spike: partículas GPU × CPU · P0
- [006__spike-captura-video-frames.md](006__spike-captura-video-frames.md) — Spike: captura de frames p/ vídeo · P0
- [007__spike-texturas-fontes-loader.md](007__spike-texturas-fontes-loader.md) — Spike: loaders de textura e de fonte · P0
- [008__favicon-conjunto.md](008__favicon-conjunto.md) — Conjunto favicon · P0 (site)
- [009__icone-app-janela.md](009__icone-app-janela.md) — Ícone de app e de janela · P1

### 010–024 — UI/hud/fontes/ícones
- [010__fontes-noto-completar-pesos.md](010__fontes-noto-completar-pesos.md) — Noto Sans 600/700/800 · P0
- [011__fonte-oswald-display.md](011__fonte-oswald-display.md) — Oswald display · P0
- [012__fontes-secundarias-mono-atkinson-anton.md](012__fontes-secundarias-mono-atkinson-anton.md) — Mono/Atkinson/Anton · P1
- [013__tokens-ui-paineis-botoes.md](013__tokens-ui-paineis-botoes.md) — Tokens, painéis, botões · P0
- [014__slots-habilidade-qwer.md](014__slots-habilidade-qwer.md) — Slots Q/W/E/R · P0
- [015__contador-sincronia-5s.md](015__contador-sincronia-5s.md) — Contador de sincronia 5 s · P0
- [016__barra-canalizacao.md](016__barra-canalizacao.md) — Barra de canalização · P0
- [017__painel-recursos-time.md](017__painel-recursos-time.md) — Painel de recursos do time · P0
- [018__prompts-controle-input.md](018__prompts-controle-input.md) — Prompts de controle (keycaps) · P0
- [019__icones-habilidades-24.md](019__icones-habilidades-24.md) — Ícones das 24 habilidades · P0
- [020__icones-recursos-itens-estados.md](020__icones-recursos-itens-estados.md) — Recursos, itens, estados · P0
- [021__icones-marcadores-mundo-minimapa.md](021__icones-marcadores-mundo-minimapa.md) — Marcadores de mundo/minimapa · P0
- [022__barra-legendas-esqueleto.md](022__barra-legendas-esqueleto.md) — Barra de legendas (esqueleto) · P0
- [023__atlas-sprites-ui.md](023__atlas-sprites-ui.md) — Atlas de sprites de UI · P2
- [024__tokens-cores-temas-daltonismo.md](024__tokens-cores-temas-daltonismo.md) — Tokens de cor/temas/daltonismo · P0

### 030–035 — Rig e animações
- [030__rig-ri-hum-01.md](030__rig-ri-hum-01.md) — Rig RI-HUM-01 · P0
- [031__biblioteca-animacoes-comum.md](031__biblioteca-animacoes-comum.md) — Biblioteca comum de animações · P0
- [032__rig-quadrupede.md](032__rig-quadrupede.md) — Rig quadrúpede RI-QUA-01 · P0
- [033__clipes-originais-comuns.md](033__clipes-originais-comuns.md) — Clipes originais comuns · P0
- [034__testes-retarget-escala.md](034__testes-retarget-escala.md) — Testes de retarget/escala · P0
- [035__spike-facial-morphs-expressoes.md](035__spike-facial-morphs-expressoes.md) — Spike facial/morphs · P2

### 040–051 — Props P0 · 055–066 — VFX
- [040__barricada-estados.md](040__barricada-estados.md) — Barricada (estados) · P0
- [041__ponte-provisoria-estados.md](041__ponte-provisoria-estados.md) — Ponte Provisória (estados) · P0
- [042__alavancas-montanha.md](042__alavancas-montanha.md) — Alavancas da Montanha ×3 · P0
- [043__placas-sincronia.md](043__placas-sincronia.md) — Placas de Sincronia · P0
- [044__marcador-estado-ilha.md](044__marcador-estado-ilha.md) — Marcador de Estado da Ilha · P0
- [045__ponto-coleta-base.md](045__ponto-coleta-base.md) — Ponto de Coleta (base) · P0
- [046__ponto-coleta-materiais.md](046__ponto-coleta-materiais.md) — Ponto de Coleta: Materiais · P0
- [047__ponto-coleta-suprimentos.md](047__ponto-coleta-suprimentos.md) — Ponto de Coleta: Suprimentos · P0
- [048__ponto-coleta-ouro.md](048__ponto-coleta-ouro.md) — Ponto de Coleta: Ouro (especulativo) · P1
- [049__nos-ilha-central.md](049__nos-ilha-central.md) — Nós da Ilha Central · P0
- [050__armadilha-improvisada.md](050__armadilha-improvisada.md) — Armadilha Improvisada · P0
- [051__bandeiras-mastros-faccoes.md](051__bandeiras-mastros-faccoes.md) — Bandeiras e mastros · P1
- [055__vfx-canalizacao.md](055__vfx-canalizacao.md) — VFX canalização · P0
- [056__vfx-construcao-poeira.md](056__vfx-construcao-poeira.md) — VFX construção/poeira · P0
- [057__vfx-propaganda-papeis.md](057__vfx-propaganda-papeis.md) — VFX propaganda (papéis) · P0
- [058__vfx-escudo-fisico.md](058__vfx-escudo-fisico.md) — VFX escudo físico · P0
- [059__vfx-gas-lacrimogeneo.md](059__vfx-gas-lacrimogeneo.md) — VFX gás lacrimogêneo · P0
- [060__vfx-impacto-corpo-a-corpo.md](060__vfx-impacto-corpo-a-corpo.md) — VFX impacto corpo-a-corpo · P0
- [061__vfx-conversao-sudito.md](061__vfx-conversao-sudito.md) — VFX conversão de Súdito · P0
- [062__vfx-sabotagem-faiscas-fumaca.md](062__vfx-sabotagem-faiscas-fumaca.md) — VFX sabotagem · P1
- [063__vfx-invisibilidade-sombra.md](063__vfx-invisibilidade-sombra.md) — VFX invisibilidade-sombra · P1
- [064__vfx-vapor-maquinas.md](064__vfx-vapor-maquinas.md) — VFX vapor · P1
- [065__vfx-lama-agua-respingo.md](065__vfx-lama-agua-respingo.md) — VFX lama/água · P1
- [066__vfx-pulso-autogestao.md](066__vfx-pulso-autogestao.md) — VFX pulso de autogestão · P1

### 070–079 — Funções e elenco base
- [070__intelectual-organizador.md](070__intelectual-organizador.md) — Intelectual · P0
- [071__artesao-artifice.md](071__artesao-artifice.md) — Artesão · P0
- [072__agitador-sabotador.md](072__agitador-sabotador.md) — Agitador · P0
- [073__campones-coletor.md](073__campones-coletor.md) — Camponês · P0
- [074__guerreiro-milicia.md](074__guerreiro-milicia.md) — Guerreiro · P0
- [075__alianca-mercantil.md](075__alianca-mercantil.md) — Aliança Mercantil · P0
- [076__sudito-trabalhador.md](076__sudito-trabalhador.md) — Súdito Trabalhador · P0
- [077__guarda-da-ilha.md](077__guarda-da-ilha.md) — Guarda da Ilha · P0
- [078__animal-ameaca-floresta.md](078__animal-ameaca-floresta.md) — Animal-ameaça da Floresta · P1
- [079__turnarounds-folhas-modelo.md](079__turnarounds-folhas-modelo.md) — Turnarounds/folhas-modelo · P1

### 080–095 — Ambiente
- [080__terreno-plataforma-ilhas.md](080__terreno-plataforma-ilhas.md) — Terreno/plataforma · P0
- [081__talude-margens-tiles.md](081__talude-margens-tiles.md) — Talude e margens · P0
- [082__aguas-mar-rio-pantano-cachoeira.md](082__aguas-mar-rio-pantano-cachoeira.md) — Águas · P0→P1
- [083__ceu-neblina-luz-procedural.md](083__ceu-neblina-luz-procedural.md) — Céu/neblina/luz · P0
- [084__vegetacao-floresta-arvores-arbustos.md](084__vegetacao-floresta-arvores-arbustos.md) — Vegetação da Floresta · P0
- [085__pedras-penhascos-montanha.md](085__pedras-penhascos-montanha.md) — Pedras/penhascos · P1
- [086__acessorios-rota-superior.md](086__acessorios-rota-superior.md) — Acessórios Rota Superior · P1
- [087__cidade-praca-predios-ruas.md](087__cidade-praca-predios-ruas.md) — Cidade: praça/prédios/ruas · P0
- [088__industrial-galpoes-fabrica-trilhos.md](088__industrial-galpoes-fabrica-trilhos.md) — Industrial e trilhos · P0
- [089__delta-mangue-vegetacao-aquatica.md](089__delta-mangue-vegetacao-aquatica.md) — Delta: mangue · P0
- [090__delta-palafitas-trapiche-embarcacoes.md](090__delta-palafitas-trapiche-embarcacoes.md) — Delta: palafitas/embarcações · P0
- [091__delta-dique-barragem-comporta.md](091__delta-dique-barragem-comporta.md) — Delta: dique/barragem · P0
- [092__pontes-definitivas.md](092__pontes-definitivas.md) — Pontes definitivas · P1
- [093__ilha-central-base-sede.md](093__ilha-central-base-sede.md) — Ilha Central: base e sede · P0
- [094__nuvens-skybox-hdri.md](094__nuvens-skybox-hdri.md) — Nuvens/skybox/HDRI · P1
- [095__dressing-ambiente-geral.md](095__dressing-ambiente-geral.md) — Dressing geral · P1

### 100–110 — Props P1 · 120–131 — Variantes/PNJ/fauna
- [100__oficina-de-campo.md](100__oficina-de-campo.md) — Oficina de Campo · P1
- [101__maquinas-greve-familia.md](101__maquinas-greve-familia.md) — Máquinas da Greve · P1
- [102__aqueduto-canal-elevado.md](102__aqueduto-canal-elevado.md) — Aqueduto: canal elevado · P0
- [103__bomba-de-madeira.md](103__bomba-de-madeira.md) — Bomba de madeira · P1
- [104__filtro-de-carvao.md](104__filtro-de-carvao.md) — Filtro de carvão · P1
- [105__roda-dagua.md](105__roda-dagua.md) — Roda d'água · P1
- [106__caravana-carroca.md](106__caravana-carroca.md) — Caravana/carroça · P1
- [107__barca-de-carga-delta.md](107__barca-de-carga-delta.md) — Barca de carga do Delta · P0
- [108__marco-rota-temporaria.md](108__marco-rota-temporaria.md) — Marco de rota temporária · P1
- [109__linha-de-defesa.md](109__linha-de-defesa.md) — Linha de Defesa · P1
- [110__andaime-de-canteiro.md](110__andaime-de-canteiro.md) — Andaime de canteiro · P2
- [120__variantes-corporacao-seis-funcoes.md](120__variantes-corporacao-seis-funcoes.md) — Variantes Corporação · P1
- [121__sudito-propagandista.md](121__sudito-propagandista.md) — Súdito Propagandista · P1
- [122__sudito-miliciano.md](122__sudito-miliciano.md) — Súdito Miliciano · P1
- [123__policial-pnj.md](123__policial-pnj.md) — Policial PNJ · P1
- [124__trabalhador-negociacao-pnj.md](124__trabalhador-negociacao-pnj.md) — Trabalhador de negociação · P1
- [125__defensor-elite.md](125__defensor-elite.md) — Defensor de Elite · P1
- [126__negociante-neutro.md](126__negociante-neutro.md) — Negociante Neutro · P1
- [127__fauna-veado-ambiente.md](127__fauna-veado-ambiente.md) — Fauna: veado · P1
- [128__fauna-capivara-ave-ambiente.md](128__fauna-capivara-ave-ambiente.md) — Fauna: capivara/ave · P2
- [129__acessibilidade-corporal-animada.md](129__acessibilidade-corporal-animada.md) — Acessibilidade corporal animada · P1
- [130__impostores-multidoes-distantes.md](130__impostores-multidoes-distantes.md) — Impostores de multidões · P2
- [131__variantes-corporais-diversidade.md](131__variantes-corporais-diversidade.md) — Variantes corporais · P1

### 140–157 — Áudio · 160–166 — Música
- [140__manifesto-aquisicao-audio.md](140__manifesto-aquisicao-audio.md) — Manifesto de aquisição de áudio · P0
- [141__sfx-movimento-passos-respiracao.md](141__sfx-movimento-passos-respiracao.md) — SFX movimento · P0
- [142__sfx-coleta-tres-recursos.md](142__sfx-coleta-tres-recursos.md) — SFX coleta · P0
- [143__sfx-construcao-barricada-ponte.md](143__sfx-construcao-barricada-ponte.md) — SFX construção · P0
- [144__sfx-habilidades-arquetipos.md](144__sfx-habilidades-arquetipos.md) — SFX habilidades (24) · P0
- [145__sfx-propaganda-papel-silencio.md](145__sfx-propaganda-papel-silencio.md) — SFX propaganda/silêncio · P0
- [146__sfx-desafio-alavancas.md](146__sfx-desafio-alavancas.md) — SFX alavancas · P0
- [147__sfx-sincronia-gas-expulsao.md](147__sfx-sincronia-gas-expulsao.md) — SFX sincronia/gás · P0
- [148__sfx-alarmes-eventos-ilha.md](148__sfx-alarmes-eventos-ilha.md) — SFX alarmes/eventos · P0
- [149__sfx-ui-clique-foco-erro-compra.md](149__sfx-ui-clique-foco-erro-compra.md) — SFX de UI · P0
- [150__vozes-esforco-tosse-respiracao.md](150__vozes-esforco-tosse-respiracao.md) — Vozes esforço/tosse · P0
- [151__vozes-murmuro-negociacao-alto-falante.md](151__vozes-murmuro-negociacao-alto-falante.md) — Murmúrio/alto-falante pt-BR · P0
- [152__ambiente-loop-floresta.md](152__ambiente-loop-floresta.md) — Loop Floresta · P0
- [153__ambiente-loop-cidade.md](153__ambiente-loop-cidade.md) — Loop Cidade · P0
- [154__ambiente-loop-industrial.md](154__ambiente-loop-industrial.md) — Loop Industrial · P0
- [155__ambiente-loop-delta-central-embarque.md](155__ambiente-loop-delta-central-embarque.md) — Loops Delta/Central/Embarque · P0
- [156__legendas-sonoras-mapa-eventos.md](156__legendas-sonoras-mapa-eventos.md) — Mapa de legendas sonoras · P0
- [157__loudness-mixagem-barramentos.md](157__loudness-mixagem-barramentos.md) — Loudness/mixagem · P0
- [160__arquitetura-stems-contextos.md](160__arquitetura-stems-contextos.md) — Arquitetura de stems · P0
- [161__pulso-percussivo-trabalho.md](161__pulso-percussivo-trabalho.md) — Pulso percussivo (**gate GDD**) · P1
- [162__camada-tensao-contestacao.md](162__camada-tensao-contestacao.md) — Camada de tensão · P1
- [163__ilha-central-pulso-final.md](163__ilha-central-pulso-final.md) — Pulso final Ilha Central · P1
- [164__menu-lobby-pospartida-creditos-musica.md](164__menu-lobby-pospartida-creditos-musica.md) — Música menu/lobby/créditos · P2
- [165__encomenda-percussao-brasileira.md](165__encomenda-percussao-brasileira.md) — Encomenda percussão BR · P1
- [166__kit-streamer-licencas-audio.md](166__kit-streamer-licencas-audio.md) — Kit streamer/licenças · P1

### 170–177 — Texturas · 178–189 — Cartazes/concepts
- [170__texturas-concreto-cidade.md](170__texturas-concreto-cidade.md) — Concreto Cidade · P0
- [171__texturas-ferrugem-chapa-industrial.md](171__texturas-ferrugem-chapa-industrial.md) — Ferrugem industrial · P0
- [172__texturas-madeira-tabuas.md](172__texturas-madeira-tabuas.md) — Tábuas de madeira · P0
- [173__texturas-terra-floresta.md](173__texturas-terra-floresta.md) — Terra Floresta · P0
- [174__texturas-lama-delta.md](174__texturas-lama-delta.md) — Lama Delta · P0
- [175__texturas-pedra-gesso-agua.md](175__texturas-pedra-gesso-agua.md) — Pedra/gesso/água · P1
- [176__decals-desgaste-superficies.md](176__decals-desgaste-superficies.md) — Decals de desgaste · P1
- [177__kit-desgaste-papel.md](177__kit-desgaste-papel.md) — Kit desgaste de papel · P1
- [178__cartazes-comuna-templates-estados.md](178__cartazes-comuna-templates-estados.md) — Cartazes Comuna · P0
- [179__cartazes-corporacao-templates-estados.md](179__cartazes-corporacao-templates-estados.md) — Cartazes Corporação · P0
- [180__placas-ilha-e-estencil.md](180__placas-ilha-e-estencil.md) — Placas ILHA-1/estêncil · P0
- [181__banners-faccoes-tecido.md](181__banners-faccoes-tecido.md) — Banners de facção · P1
- [182__murais-inworld.md](182__murais-inworld.md) — Murais in-world ×3 · P1
- [183__key-art-hero.md](183__key-art-hero.md) — Key art hero · P0
- [184__concepts-rotas-estados.md](184__concepts-rotas-estados.md) — Concepts rota×estado · P1
- [185__closes-materiais-referencia.md](185__closes-materiais-referencia.md) — Closes de materiais · P1
- [186__retratos-funcoes.md](186__retratos-funcoes.md) — Retratos das funções · P1
- [187__arte-tela-titulo-loading.md](187__arte-tela-titulo-loading.md) — Arte título/loading · P0
- [188__masters-sociais-og-github.md](188__masters-sociais-og-github.md) — Masters OG/GitHub · P0
- [189__folhas-visuais-suditos-seguranca.md](189__folhas-visuais-suditos-seguranca.md) — Folhas Súditos/segurança · P2

### 200–218 — UI componentes/telas
- [200__vitais-jogador.md](200__vitais-jogador.md) — Vitais do jogador · P0
- [201__painel-equipe-cinco.md](201__painel-equipe-cinco.md) — Painel de equipe · P0
- [202__minimapa-esquematico.md](202__minimapa-esquematico.md) — Minimapa esquemático · P1
- [203__prompt-interacao-contextual.md](203__prompt-interacao-contextual.md) — Prompt contextual (F) · P0
- [204__banner-objetivo-feed-eventos.md](204__banner-objetivo-feed-eventos.md) — Banner/feed de eventos · P0
- [205__loja-oficina-ui.md](205__loja-oficina-ui.md) — Loja/Oficina (UI) · P0
- [206__mapa-completo.md](206__mapa-completo.md) — Mapa completo · P1
- [207__tela-titulo.md](207__tela-titulo.md) — Tela-título · P0
- [208__tela-embarque-funcoes.md](208__tela-embarque-funcoes.md) — Tela de embarque · P0
- [209__tela-pause.md](209__tela-pause.md) — Tela de pausa · P0
- [210__tela-configuracoes.md](210__tela-configuracoes.md) — Configurações · P0
- [211__tela-carregamento-conexao.md](211__tela-carregamento-conexao.md) — Carregamento/conexão · P1
- [212__tela-pos-partida.md](212__tela-pos-partida.md) — Pós-partida · P1
- [213__tela-creditos-licencas.md](213__tela-creditos-licencas.md) — Créditos/licenças · P1
- [214__tela-lobby-servidores-federados.md](214__tela-lobby-servidores-federados.md) — Lobby federado · P2
- [215__tela-replay-ui.md](215__tela-replay-ui.md) — Replay (UI) · P2
- [216__cursor-proprio.md](216__cursor-proprio.md) — Cursor próprio · P2
- [217__chat-wheel-pings.md](217__chat-wheel-pings.md) — Chat-wheel/pings · P2
- [218__controles-touch-opcionais.md](218__controles-touch-opcionais.md) — Touch opcional · P2

### 220–239 — Vídeo
- [220__biblioteca-capturas-mestra.md](220__biblioteca-capturas-mestra.md) — Biblioteca de capturas · P0
- [221__loop-titulo-vinheta-abertura.md](221__loop-titulo-vinheta-abertura.md) — Loop título/vinheta · P1
- [222__vinhetas-ilha-x12.md](222__vinhetas-ilha-x12.md) — Vinhetas de ilha ×12 · P1
- [223__sequencia-entrar-desafio.md](223__sequencia-entrar-desafio.md) — Sequência entrar · P1
- [224__sequencia-sincronia-falha-gas.md](224__sequencia-sincronia-falha-gas.md) — Sequência sincronia/gás · P0
- [225__sequencia-conversao-propaganda.md](225__sequencia-conversao-propaganda.md) — Sequência conversão · P0
- [226__sequencia-greve.md](226__sequencia-greve.md) — Sequência greve · P0
- [227__sequencia-autogestao-ilha-central.md](227__sequencia-autogestao-ilha-central.md) — Sequência autogestão · P0
- [228__telas-vitoria-derrota-animadas.md](228__telas-vitoria-derrota-animadas.md) — Vitória/derrota animadas · P0
- [229__trailer-principal.md](229__trailer-principal.md) — Trailer principal · P0
- [230__teasers-15s-vertical-horizontal.md](230__teasers-15s-vertical-horizontal.md) — Teasers 15 s · P1
- [231__cortes-6s-30s-microtrailer.md](231__cortes-6s-30s-microtrailer.md) — Cortes/microtrailer · P1
- [232__clips-devlog-feature.md](232__clips-devlog-feature.md) — Clips de devlog · P1
- [233__tutoriais-video-opcionais.md](233__tutoriais-video-opcionais.md) — Tutoriais opcionais · P2
- [234__exportacao-replay-video.md](234__exportacao-replay-video.md) — Export replay vídeo · P1
- [235__gifs-webm-docs.md](235__gifs-webm-docs.md) — GIFs/WebM docs · P0
- [236__poster-thumbnail-trailer.md](236__poster-thumbnail-trailer.md) — Poster/thumbnail · P0
- [237__end-slate-logo-sting.md](237__end-slate-logo-sting.md) — End slate/sting · P0
- [238__motion-ui-tokens.md](238__motion-ui-tokens.md) — Motion de UI · P0
- [239__kit-imprensa-video.md](239__kit-imprensa-video.md) — Kit de imprensa vídeo · P1

### 240–257 — Distribuição e auditoria final
- [240__masters-distribuicao.md](240__masters-distribuicao.md) — Masters de distribuição · P1
- [241__steam-capsulas-loja.md](241__steam-capsulas-loja.md) — Steam: cápsulas · P1
- [242__steam-biblioteca-assets.md](242__steam-biblioteca-assets.md) — Steam: biblioteca · P1
- [243__steam-eventos-overrides.md](243__steam-eventos-overrides.md) — Steam: eventos · P2
- [244__itch-pagina-assets.md](244__itch-pagina-assets.md) — itch.io · P1
- [245__github-social-readme.md](245__github-social-readme.md) — GitHub social/README · P1
- [246__discord-comunidade-assets.md](246__discord-comunidade-assets.md) — Discord · P2
- [247__youtube-canal-assets.md](247__youtube-canal-assets.md) — YouTube · P1
- [248__twitch-assets.md](248__twitch-assets.md) — Twitch · P2
- [249__telegram-assets.md](249__telegram-assets.md) — Telegram · P2
- [250__press-kit-completo.md](250__press-kit-completo.md) — Press kit · P1
- [251__materiais-ligas-servidores.md](251__materiais-ligas-servidores.md) — Ligas/servidores · P2
- [252__site-og-diagramas-docs.md](252__site-og-diagramas-docs.md) — Site/OG/diagramas · P1
- [253__badges-build-visuais.md](253__badges-build-visuais.md) — Badges · P2
- [254__checklist-publicacao-assets.md](254__checklist-publicacao-assets.md) — Checklist de publicação · P1
- [255__pacote-modulo-auditoria-final.md](255__pacote-modulo-auditoria-final.md) — Auditoria final do pacote · P1
- [256__revisao-anual-licencas-fontes.md](256__revisao-anual-licencas-fontes.md) — Revisão anual de licenças · P2
- [257__correcao-copyright-creditos.md](257__correcao-copyright-creditos.md) — Correção COPYRIGHT/créditos · P0

---

*Fechamento: nenhum asset foi produzido/baixado — são briefings de produção.
Próximo passo executável: ciclo SDD "fundação P0" = aprovar `001`, executar os
spikes `004–007` e corrigir `257`, antes de qualquer escrita em `assets/`.*
