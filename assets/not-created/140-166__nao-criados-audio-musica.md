# 140–166 — Não criados: áudio (140–157) e música (160–166)

Auditoria de assets **não criados** do Insurgência, a partir dos briefings
`docs/research/briefings-assets-2026-12-12/140__*.md` … `157__*.md` e
`160__*.md` … `166__*.md` (25 briefings lidos integralmente; 158/159 não
existem neste bloco). Nenhum áudio foi criado ou baixado nesta auditoria —
só leitura do repo, grep no código e fetch de páginas primárias.

## Resumo executivo

- **Áudio presente no repo: zero.** `find assets tools` (e repo inteiro,
  fora `target/`/`.git`) por `*.ogg`, `*.wav`, `*.mp3`, `*.flac` retorna
  **0 arquivos** [EV local, 12/12/2026]. Em `tools/originals/piloto-003/`
  há só `gerar_piloto.py`, `piloto.png`, `triangulo-teste.glb` — o
  piloto-003 **não é áudio** [EV local].
- `assets/modulos/insurgencia-vanilla/audio/` contém **só `README.md`**
  (308 B): nenhum `.ogg` embarcado [EV local].
- `assets/manifest.json` tem **1 ativo, tipo `fonte`** (Noto Sans) e
  **0 linhas de áudio**: nenhuma proveniência de som existe ainda [EV local].
- Código cliente: **0 referências** a `AudioPlayer`, `AudioLoader`,
  `bevy_audio`, `PlaybackSettings`, `AudioSink`, `Handle<Audio>` ou
  extensões `.ogg`/`.wav` em `crates/` (`grep` sem matches; único
  `AssetServer.load` do cliente é a fonte TTF) [EV local]. Ducking,
  barramentos e fades — que são código, não arquivos — também não existem.
- **Downloads CC0 feitos: 0. Gravações pt-BR feitas: 0.** Todos os itens
  dos briefings que pressupõem download Kenney/Freesound ou gravação
  própria (voz, gás, alavanca, murmúrio, aplauso, percussão) estão
  integralmente por fazer.
- **Planejado (soma das linhas dos briefings): ~176–182 arquivos de áudio**
  distintos (one-shots, loops/beds, stems), todos ausentes. Contagem por
  sistema na seção seguinte; 144 contribui 29–35 novos fora reusos.
  Divergências de soma interna dos briefings: 141 declara “22 arquivos”
  mas suas linhas somam 23 (4+4+4+3+3+2+2+1); 143 declara “12–13” mas
  suas linhas somam 13 sem o loop opcional e 14 com ele [EV — leitura].
- **Música 161–163: BLOQUEADO por gate do GDD §13.4** (decisão A emenda
  ou B módulo pós-MVP desligável não registrada no §9 do 161). **165:
  impossível sem contrato** (nenhum mestre mapeado, nenhuma consulta,
  nenhum contrato — `docs/encomenda165/` ausente [EV local]). **166:
  depende dos arquivos** (kit por faixa pressupõe manifesto + faixas
  finais; `kit-streamer/` ausente [EV local]).

## Método e evidência de inventário [EV local, 12/12/2026]

| Checagem | Comando / leitura | Resultado |
|---|---|---|
| Arquivos de áudio em `assets/` + `tools/` | `find assets tools -iname '*.ogg' -o -iname '*.wav' -o -iname '*.mp3' -o -iname '*.flac'` | **0** |
| Mesmo filtro no repo (sem `target/`, `.git`) | `find . … -iname '*.ogg' …` | **0** |
| Módulo vanilla | `ls assets/modulos/insurgencia-vanilla/audio/` | só `README.md` |
| Manifesto | leitura de `assets/manifest.json` | 1 entrada (`tipo: fonte`); **áudio: 0** |
| Licenças | `ls assets/LICENSES/` | `CC0-1.0.txt`, `CC-BY-4.0.txt`, `MIT.txt`, `OFL-1.1.txt` (textos genéricos; **nenhum snapshot por som**) |
| Código de áudio | `grep -rn 'AudioPlayer\|bevy_audio\|PlaybackSettings\|\.ogg'` em `crates/` | **0 matches** |
| Scripts do 157 | `ls tools/audio/` | inexistente (`medir.sh`/`normalizar.sh` não existem) |
| JSON do 156 | `find . -name 'legendas*'` | **nenhum arquivo** (só o briefing 156) |
| Docs do 165 | `ls docs/encomenda165/` | inexistente |
| Kit do 166 | `find . -name '*kit-streamer*'` | só o briefing 166 |
| Cliente | `crates/cliente/Cargo.toml` | `bevy = "=0.20.1"`, features `3d`/`ui`; zero uso de áudio no código |

## Web primária (EN) / PT–ES mínima — sem baixar nada

- **Freesound — conta necessária para baixar: [EV].** A FAQ primária
  (`https://freesound.org/help/faq/`, fetch em 12/12/2026) diz, na seção
  “How do I download a sound?”: *“first make sure you are logged into your
  registered account”* [EV]. A página do som-exemplo “FOOTSTEP IN GRAVEL”
  (SamuelGremaud/429182, citado no 141) exibe selo **Creative Commons 0**,
  texto de licença CC0 e botão/link **“Login to download”**
  (`/people/SamuelGremaud/sounds/429182/download/…wav`) [EV — fetch da
  página do som]. Ou seja: página e badge são públicos; o **download
  exige login/conta** — fluxo manual som a som, como registram 140 §9 e
  150 §5. Nenhum download foi executado nesta auditoria.
- **Kenney Audio — CC0 e download direto: [EV] página/CC0; [NV] download
  final sem conta.** `https://kenney.nl/support` declara que todos os
  assets das páginas são domínio público **CC0** e que atribuição **não**
  é obrigatória [EV — fetch]. As páginas `impact-sounds` (130 assets) e
  `interface-sounds` (100 assets) abriram com selo “CC0 License”, botão
  **Download** e a opção *“Continue without donating…”*, **sem pedido de
  login visível** no conteúdo retornado [EV — fetch]. Como esta auditoria
  tinha ordem de **não baixar**, o clique final de download **não foi
  executado**: afirmar “download sem conta” como fato testado seria
  extrapolação — fica **[NV]** até um download manual registrado.
- **PT/ES: [NV] nesta auditoria.** As buscas multilíngues dos briefings
  (140 §6: EN/PT-BR/ES; 141 §5 item 3: candidatos de madeira PT/ES
  “quick steps on wood floor 1”, “PASOS SOBRE MADERA”) terminaram **[NV]**
  porque os itens não foram reabertos. A busca web ao vivo desta sessão
  retornou HTTP 429 (rate limit) nas três consultas; portanto **nenhuma
  conclusão nova PT/ES** além do **[NV]** já registrado nos briefings.

## Taxonomia de status usada na tabela

- `NAO-CRIADO · download CC0 não-feito` — fonte Kenney/Freesound existe
  no papel, nenhum arquivo baixado/fatiado.
- `NAO-CRIADO · gravação pt-BR não-feita` — sessão própria (com cessão)
  não realizada.
- `NAO-CRIADO · código/mix (cliente)` — ducking, barramento, fade,
  roteamento: comportamento a implementar em Rust, **sem arquivo**.
- `NAO-CRIADO · documento/JSON/scripts` — artefato de texto a gerar.
- `BLOQUEADO · GATE GDD §13.4` — 161 sem decisão registrada; 162/163
  herdam o bloqueio nas células B/I3.
- `IMPOSSIVEL-SEM-CONTRATO` — 165 sem mapeamento/consulta/contrato.
- `DEPENDE-DE-ARQUIVOS` — 166 (e células executáveis do 160) só fecha
  sobre faixas finais de 140–165.

## Contagens planejadas × presentes (por briefing)

| ID | Arquivos de áudio planejados (linhas do briefing) | Presentes hoje |
|---|---|---|
| 140 | 0 (manifesto/schema) | manifesto de áudio: 0 linhas |
| 141 | 23 por linhas (“22” declarados) | 0 |
| 142 | 11 | 0 |
| 143 | 13 (+1 loop opcional = 14) | 0 |
| 144 | 29–35 novos + reusos de 141/142/143/145 | 0 |
| 145 | 5 papel + 1 ducking (mix) | 0 |
| 146 | 5 | 0 |
| 147 | 8 | 0 |
| 148 | 6 + 1 mix (sabotagem) | 0 |
| 149 | 4 novos + 2 reusos | 0 |
| 150 | 15 (14 sem o pigarro P1) | 0 |
| 151 | 5 (2 loops + 3 alto-falante) | 0 |
| 152 | 6 (3 P0 manhã + 3 P2 noite) | 0 |
| 153 | 6 (3 P0 dia + 3 P2 noite) | 0 |
| 154 | 6 (3 P0 dia + 3 P2 noite) | 0 |
| 155 | 8 | 0 |
| 156 | 0 áudio (24 linhas de legenda → JSON) | JSON: 0 |
| 157 | 0 áudio (2 scripts + barramentos) | scripts: 0 |
| 160 | 0 áudio novo (matriz/roteamento) | código: 0 |
| 161 | 9 stems B (condicional ao GATE) | 0 |
| 162 | 5 (4 loops + 1 campainha) | 0 |
| 163 | 6 base (+ I3 condicional = o stem do 161) | 0 |
| 164 | 5 temas/stings (módulo P2) | 0 |
| 165 | 0 próprios (masters/derivados por contratação) | 0 |
| 166 | 0 áudio (kit documental) | kit: 0 |

## Tabela principal — por ID/subitem

| ID | som/stem | status | evidência | depende | próximo passo concreto | bloqueador |
|---|---|---|---|---|---|---|
| 140 | `assets/manifest.json` seção áudio (schema §6 do briefing) | NAO-CRIADO · documento/schema | manifesto atual só tem 1 entrada `fonte`; 0 linhas `tipo=audio` [EV local] | — | Aprovar schema mínimo e ciclo SDD próprio | nenhum além da decisão de schema |
| 140 | `assets/LICENSES/` snapshots datados por som + auditoria arquivo a arquivo | NAO-CRIADO · documento | `LICENSES/` só tem textos genéricos CC0/BY/MIT/OFL, nenhum snapshot de página de som [EV local] | downloads de 141–155, 150–151 | Para cada som baixado/gravado: snapshot da página do detentor + hash antes da cópia | depende dos downloads/gravações existirem |
| 140 | `assets/REUSE.toml` anotações de áudio | NAO-CRIADO · documento (parcial) | `REUSE.toml` existe, mas sem diretórios de áudio povoados ([NV] versão exata REUSE 3.3 no 140 §3) | 140 schema | Acrescentar anotações por diretório de áudio quando os dirs existirem | [NV] versão REUSE |
| 141 | `passo_terra_01..04.ogg`, `passo_pedra_01..04.ogg` (8) | NAO-CRIADO · download CC0 | Kenney RPG Audio (50, CC0) citado no 141 §5; repo com 0 `.ogg` [EV local] | 140 | Baixar pacote Kenney manualmente, fatiar pools, mono, registrar manifesto | conta não exige p/ Kenney [NV download final]; curadoria por escuta |
| 141 | cascalho a partir de Freesound 429182 “FOOTSTEP IN GRAVEL” (47,868 s) | NAO-CRIADO · download CC0 não-feito | página fetcheda: selo CC0 + “Login to download” [EV web]; nenhum arquivo local [EV local] | 140; conta Freesound | Criar/usar conta, baixar, fatiar trechos sem aves, mono, manifesto | login Freesound obrigatório [EV] |
| 141 | `passo_madeira_01..04.ogg` (4) | NAO-CRIADO · download CC0 ([NV] item) | candidatos PT/ES não reabertos no 141 §5 = [NV] | 140 | Reabrir páginas candidatas e confirmar badge CC0/BY, ou gravar | badge não confirmado |
| 141 | `passo_poca_01..03.ogg`, `passo_lama_01..03.ogg` (6) | NAO-CRIADO · gravação não-feita | 141 §5 item 4: gravação externa própria ou CC0 equivalente [NV item] | 140 | Sessão de campo curta com cessão FOSS ou curadoria CC0 item a item | cessão/sessão não realizadas |
| 141 | `roupa_passada_01..02.ogg` (2, P1 opcional) | NAO-CRIADO · download/gravação | idem 141 §3 item 6 | 140 | Incluir só se o pool base passar no QA cego de superfícies | opcional P1 |
| 141 | `respiracao_folego_baixo_01..02.ogg`, `expiracao_02.ogg` (3) | NAO-CRIADO · gravação não-feita | 141 §5 item 5: “gravar (não usar voz de desconhecido sem cessão)” | 140, cessões | Gravar 2 ciclos completos com cessão escrita | cessão de voz pendente |
| 142 | `coleta_materiais_01..03.ogg`, `coleta_suprimentos_01..03.ogg` (6) | NAO-CRIADO · download CC0 | Kenney Impact (130) / RPG Audio CC0 no 142 §5; 0 arquivos locais [EV local] | 140 | Baixar Kenney, fatiar metal/couro, teste cego 9/10 dos 3 recursos | timbre pós-download [NV pool exato] |
| 142 | `coleta_ouro_01..03.ogg` (3) | NAO-CRIADO · download CC0 | Kenney Casino Audio (50, CC0) tags chip/card/dice no 142 §5 | 140 | Fatiar chocalho de moedas sem ambiência de cassino, ou regravar moedas na mão | vazamento de sala de jogo [NV] |
| 142 | `coleta_fechou.ogg`, `coleta_esgotado.ogg` (2) | NAO-CRIADO · gravação não-feita | 142 §5 item 3: composto próprio de foley | 140, cessão | Gravar estalo madeira/couro e montar camada seca | sessão não realizada |
| 143 | `martelo_madeira_01..06.ogg`, `serra_curta_01..02.ogg`, `madeira_ranger_01..02.ogg` (10) | NAO-CRIADO · download CC0 | Kenney Impact (130, CC0) no 143 §5; 0 locais [EV local] | 140, 144 (esqueleto canalização) | Fatiar pool com pitch ±3% declarado por derivado | timbre sintetizado demais → regravar [NV] |
| 143 | `corda_tensionando.ogg`, `assentamento_barricada.ogg`, `assentamento_ponte.ogg` (3) | NAO-CRIADO · gravação não-feita | 143 §5 item 2: corda real + tábuas, cessão FOSS | 140 | Sessão de canteiro (corda/tábuas) com ficha | sessão não realizada |
| 143 | `obra_loop_trabalho.ogg` (1, opcional) | NAO-CRIADO · gravação/opcional | item só entra se spike de canalização pedir (143 §3/§9) | 144 spike | Decidir no spike; se não pedir, descartar | sem spike |
| 144 | esqueleto S1–S5: `hab_cast_generico`, `hab_canaliza_loop`, `hab_completa_seca`, `hab_interrompida_estalo` (0,30 s), `hab_erro_surdo` | NAO-CRIADO · gravação + download CC0 | esqueleto é pré-condição de todas as canalizações (144 §5); 0 áudios locais [EV local] | 140; famílias 142/143/145/146/147 | Gravar estalo mecânico real (S4) e erro surdo (S5) antes das famílias | cessão das gravações |
| 144 | 6 arquétipos materiais (impacto, escudo, armadilha, vapor/sabotagem, escambo, papel) ~29–35 arquivos novos no total do ID | NAO-CRIADO · download CC0 + gravação + reusos | impacto/escudo/armadilha via Kenney Impact; escambo reusa 142; papel reusa 145; vapor [NV item] (144 §5) | 140, 142, 143, 145, 146, 147 | Montar famílias por reuso referenciado (sem duplicar hash); vapor por gravação própria se CC0 não confirmar | vapor CC0 [NV]; escudo tábua exige gravação [NV pool] |
| 144 | mapeamento das **24 habilidades** QWER (detalhe abaixo) | NAO-CRIADO (todas) | tabela §3 do 144 lista 24; nenhum `.ogg` local [EV local] | esqueleto + arquétipos acima | Implementar disparo por evento do espelho local após os stems existirem | depende de todos os stems de 144/141–143/145 |
| 145 | `papel_sacudir_01..02.ogg`, `papel_folhear_01..02.ogg`, `papel_pousar.ogg` (5) | NAO-CRIADO · download CC0 não-feito | Freesound Breviceps/447932 “Paper” e OwlStorm/151231 “Crumpling Paper” com badge CC0 no 145 §5–6; nenhum download local [EV local] | 140; conta Freesound | Baixar os 2 CC0, fatiar/mono, descartar trechos de amassar | login Freesound [EV]; trecho OwlStorm [NV] |
| 145 | silêncio de conversão = ducking 2 s (≤0,5 s até o fundo) | NAO-CRIADO · código/mix (cliente) — **sem arquivo** por desenho | 145 §2 LOCK: proibido “arquivo de silêncio”; grep `AudioPlayer`/`ducking` em `crates/` = 0 [EV local] | spike `audio-design` (volume por sink/bus) | Implementar automação de ganho no cliente ligada ao tick de conversão | spike de ducking em Bevy 0.20.1 [NV roteiro] |
| 146 | `alavanca_clique_1/2/3.ogg` (+0/+2/+4 semitons), `alavanca_confirmacao.ogg`, `alavanca_erro_reset.ogg` (5) | NAO-CRIADO · gravação não-feita (preferencial) | 146 §5: gravação própria preferível; clique Freesound [NV item]; Kenney Impact alternativa | 140 | Gravar alavanca metálica real; derivar pitches 2–3 em edição declarada | sessão não realizada; fonte CC0 [NV] |
| 147 | `sincronia_clique_1/2/3.ogg`, `sincronia_confirmacao.ogg` (4) | NAO-CRIADO · gravação/CC0 [NV item] | mesma estratégia do 146 (147 §5 item 1) | 140, 146 (fonte comum) | Reusar fonte metálica do 146 com pitch crescente declarado | [NV] pool Freesound |
| 147 | `gas_hiss_loop.ogg` (loop 2–3 s, corte no tick 90) | NAO-CRIADO · gravação não-feita | 147 LOCK: gás/tosse/baque são gravação própria | 140 | Gravar hiss de válvula/spray em ambiente controlado | sessão não realizada |
| 147 | `gas_tosse_01..02.ogg`, `gas_baque_expulsao.ogg` (3) | NAO-CRIADO · gravação pt-BR/interpretação não-feita | 147 §5–6: tosse de voluntário com cessão de voz específica | 140, cessões de voz | Sessão de tosse/baque com termo “voz para SFX em jogo FOSS” | cessões de voz pendentes |
| 148 | `alarme_industrial_01.ogg`, `alarme_industrial_02.ogg`, `ilha_reconquistada_alarme.ogg` (3) | NAO-CRIADO · download CC0 ([NV] item) | 148 §5: “2 fontes CC0” da síntese, nenhum item reaberto nesta onda = [NV] | 140; conta Freesound se Freesound | Reabrir páginas dos alarmes, confirmar badge por som, baixar | itens não reabertos [NV] |
| 148 | `ilha_convertida_swell.ogg`, `autogestao_pulso.ogg` (2) | NAO-CRIADO · composição sobre material licenciado/gravado | 148 §5 item 2: compor de camadas já fichadas (145 + vozes + bed) | 140, 145, 151, 152–155 | Montar swell só de ruído/papel/voz, sem notas, resolvendo em silêncio | depende das camadas-fonte existirem |
| 148 | `aplauso_contido.ogg` (1) | NAO-CRIADO · gravação não-feita | 148 §5 item 3: palmas reais contidas; stock de estádio é EXCLUDE | 140, cessões | Gravar assembleia contida com cessão coletiva | sessão não realizada |
| 148 | sabotagem completa = ganho do loop de máquina → 0 | NAO-CRIADO · código/mix — **sem arquivo** | 148 §3 item 7 e 154 §3: automação, não arquivo; grep em `crates/` = 0 [EV local] | 154 bed + 157 barramentos | Implementar fade ~0,5 s do bus `ambiente` no evento de sabotagem | depende do bed 154 existir |
| 149 | `ui_clique.ogg`, `ui_foco.ogg`, `ui_volta.ogg`, `ui_abrir_painel.ogg` (4) | NAO-CRIADO · download CC0 | Kenney Interface Sounds (100, CC0) no 149 §5; página fetcheda com Download/CC0 [EV web]; 0 locais | 140 | Baixar pacote, curadoria por escuta descartando sci-fi | seleção por escuta [NV] |
| 149 | `ui_erro_surdo.ogg` (=144/S5), `ui_compra.ogg` (=142 Ouro) — reusos, sem arquivo novo | NAO-CRIADO · reuso referenciado | 149 LOCK: um erro só no jogo, um som de Ouro só; hashes devem ser os dos IDs donos | 144/S5, 142 | Referenciar no manifesto, nunca duplicar arquivo | depende de 144 e 142 |
| 150 | `voz_esforco_a_01..03.ogg`, `voz_esforco_b_01..03.ogg` (6) | NAO-CRIADO · download CC0 não-feito | 150 §5: curadoria CC0 no Freesound, selo por página; nenhum item além de respiração/tosse verificado | 140, conta Freesound | Curadoria item a item com snapshot+hash antes da cópia | login Freesound [EV]; qualidade CC0 [NV] |
| 150 | `voz_respiracao_baixo_a/b_01.ogg` (2) | NAO-CRIADO · download CC0 não-feito | respiração pesada OwlStorm/151206 com selo CC0 citado no 150 §4; sem download local [EV local] | 140, conta Freesound | Baixar item verificado e/ou gravar ciclos com cessão | login [EV]; timbre B pode não existir [NV] |
| 150 | `voz_tosse_gas_a_01..03.ogg`, `voz_tosse_gas_b_01..03.ogg` (6) | NAO-CRIADO · download CC0 não-feito | busca CC0 de tosse masculina (SoundDesignForYou) no 150 §4; selo por item [NV] além dos 2 verificados | 140, conta Freesound | Confirmar selo na página no dia do download; fallback pitch-shift A ±10% ou gravação | licenças item a item [NV] |
| 150 | `voz_limpar_garganta_a_01.ogg` (1, P1 opcional) | NAO-CRIADO · download/gravação opcional | 150 §3 opcional | idem esforço | Só produzir se o pool de esforço passar no QA | opcional P1 |
| 151 | `voz_murmuro_delta_01/02.ogg` (2 loops 45–60 s pt-BR) | NAO-CRIADO · gravação pt-BR não-feita | 151 LOCK: gravar pt-BR, proibido banco estrangeiro “neutro”; nenhuma gravação no repo [EV local] | 150 (método/cessão), cessões de 4–8 pessoas | Sessão de grupo com fragmentos de negociação roteirizados + termos assinados | cessões + sessão não realizadas; modelo jurídico [NV] |
| 151 | `voz_altofalante_cidade_01..03.ogg` (3 one-shots megafone) | NAO-CRIADO · gravação pt-BR não-feita | idem; P1 semi-inteligível, P2 inteligível plena | idem + roteiro aprovado | Gravar locutor com HP ~300 Hz/presença, 3 frases aprovadas | casting/roteiro não fechados |
| 151 | `roteiro-altofalante.md` (doc fora do pacote) | NAO-CRIADO · documento | não existe no repo (só o briefing 151) [EV local] | sessão do 151 | Registrar texto exato, locutor e data de cada tomada na sessão | depende da sessão |
| 152 | manhã P0: `ambiente_floresta_manha.ogg` + stems `camada1_vento`, `camada2_aves` (3 loops 45–60 s) | NAO-CRIADO · download CC0 não-feito | candidatos CC0 KaleidacousticsAudio/627064 e Magnesus/723913 verificados no 152 §4; nenhum arquivo local [EV local] | 140, 157 (medição), conta Freesound | Baixar, costurar loop, separar stems, manifesto | login [EV]; fauna europeia [NV audição] |
| 152 | noite P2: `ambiente_floresta_noite.ogg` + 2 stems (3) | NAO-CRIADO · download/gravação P2 | variante só com gatilho dia/noite no cliente (152 §3) | 152 manhã + gatilho visual | Produzir só se o cliente tiver variante noite | gatilho inexistente hoje |
| 153 | dia P0: `ambiente_cidade_dia.ogg` + `camada1_rua` (2) | NAO-CRIADO · download CC0 ([NV] itens) | 153 §4: nenhum item urbano verificado item a item = [NV] | 140, 157, conta Freesound | Curadoria “city ambience/crowd distant” sem fala inteligível nem sirene | itens [NV]; multidão estrangeira [NV] |
| 153 | dia P0: `camada2_murmuro` (tomada de rua própria) | NAO-CRIADO · gravação não-feita | proibido reusar murmúrio do Delta; depende de tomada própria (153 §3) | 151 (plano de gravação) | Gravar rua pt-BR na mesma sessão-planejada do 151 | sessão do 151 não realizada |
| 153 | noite P2: mix + `camada1_rua` + `camada2_eco` (3) | NAO-CRIADO · download P2 | idem noite do 152 | gatilho noite no cliente | Só com gatilho visual confirmado | gatilho inexistente |
| 154 | dia P0: `ambiente_industrial_dia.ogg` + `camada1_maquinas` + `camada2_vapor` (3 loops) | NAO-CRIADO · download CC0 ([NV] itens) | 154 §4: nenhum item fabril verificado item a item = [NV] | 140, 157, conta Freesound | Curadoria de ciclo fabril regular sem voz/rádio; costurar sobre o ciclo | itens [NV]; vozes de fundo [NV] |
| 154 | noite P2: mix + 2 stems (3) | NAO-CRIADO · download/gravação P2 | 154 §5 item 4 | gatilho noite | Idem 152/153 | gatilho inexistente |
| 154 | parada de sabotagem (bed → 0) | NAO-CRIADO · código/mix — sem arquivo | ver linha 148/sabotagem | bed 154 + 157 | Automação de ganho do bus (ver 148) | depende do bed |
| 155 | Delta manhã: `ambiente_delta_manha.ogg` + `camada1_pantano` original + `camada2_murmuro` (=151) (3) | NAO-CRIADO · gravação/montagem original não-feita | 155 §4: camada 1 é produção original BR ou montagem documentada de componentes CC0, não item único de banco | 140, 151 | Sessão de campo em água rasa BR ou montagem CC0 componente a componente no manifesto | orçamento/tempo de campo [NV valor] |
| 155 | `ambiente_delta_noite.ogg` (1) | NAO-CRIADO · gravação/montagem P2 | 155 §3 variante noite | camada 1 do Delta | Idem, variante escura com grilos distantes | depende da camada 1 |
| 155 | `ambiente_central_dia.ogg`, `ambiente_central_noite.ogg` (2, P1) | NAO-CRIADO · download CC0 ([NV] itens) | 155 §4: Central/Embarque por curadoria, nenhum item verificado = [NV] | 140, 157 | Curadoria de pátio de gesso com eco curto real | itens [NV] |
| 155 | `ambiente_embarque_cais.ogg` + `camada2_cordas` (2, P1) | NAO-CRIADO · download CC0 ([NV] itens) | idem | 140, 157 | Curadoria cais/cordas esparsas | itens [NV] |
| 156 | tabela canônica evento→assinatura→legenda (o próprio briefing 156, 24 linhas) | NAO-CRIADO · consumido em código (a tabela-fonte existe como briefing) | briefing 156 existe em `docs/research/…`, mas **nenhum JSON/código a consome**: `find legendas*` = 0 e grep `legenda` em `crates/cliente/src/` = 0 [EV local] | assinaturas 150–155 + 157 | Gerar `legendas-eventos.json` a partir da tabela (sem redigitar) na implementação do 022 | implementação do 022 não feita |
| 156 | `legendas-eventos.json` machine-readable | NAO-CRIADO · documento/JSON a gerar | 156 §3: “a gerar na implementação do 022”; ausente no repo [EV local] | tabela do 156 | Gerar e conferir diff contra a tabela; chaves estáveis #1–24 | depende do 022 |
| 157 | `tools/audio/medir.sh` (relatório `ebur128` I/S/LRA+TPK) | NAO-CRIADO · script | `tools/audio/` inexistente [EV local] | arquivos de 150–155 para medir | Implementar script com alvos explícitos e `ffmpeg -version` no relatório | FFmpeg local × CI [NV versões] |
| 157 | `tools/audio/normalizar.sh` (`loudnorm` 2 passos, só beds/loops) | NAO-CRIADO · script | idem | beds 152–155 | Implementar passe 1 mede / passe 2 normaliza com registrados | reversão linear→dinâmico [NV] |
| 157 | barramentos master/ambiente/vozes/sfx/ui + automações (ducking conversão, sabotagem→0, fade 2 s) | NAO-CRIADO · código/mix (cliente) | tabela §4 do 157 é especificação; grep de áudio em `crates/` = 0 [EV local] | todos os stems 141–155 | Nomear buses no cliente e ligar automações a eventos do espelho local | depende dos arquivos medidos |
| 160 | matriz contexto×camada×I0–I3 executável + roteamento por volume (fade 2 s) no cliente | NAO-CRIADO · documento-matriz executável/código | o briefing-matriz existe, mas nenhum roteamento em código (grep áudio = 0) e nenhuma célula A tem arquivo (152–155 = 0) [EV local] | 152–155 (células A), 161 GATE (coluna B) | Implementar roteamento após beds; célula órfã vira pendência, nunca download substituto | beds ausentes; GATE do 161 |
| 160 | lista de gatilhos de mixagem + orçamento de vozes simultâneas verificado | NAO-CRIADO · documento/código | entregáveis 3–4 do 160 §3 não existem como artefatos no repo além do briefing | eventos de legenda 156 | Extrair gatilhos dos eventos do espelho local; smoke minimizado p/ teto de vozes [NV limite fino na 0.20.1] | depende de 156 + cliente com áudio |
| 161 | `pulso_floresta_I1/I2.ogg`, `pulso_cidade_I1/I2.ogg`, `pulso_industrial_I1/I2.ogg`, `pulso_delta_I1/I2.ogg` (8 stems B) | **BLOQUEADO · GATE GDD §13.4** + NAO-CRIADO | 161 §9: campo “Decisão de GATE: ___” vazio; produção proibida sem (A) emenda ao §13.4 ou (B) módulo pós-MVP desligável [EV — leitura] | decisão GATE registrada; sessão de foley/encomenda 165 | **1º passo é a decisão escrita (A) ou (B)**; só então sessão de ferramentas reais | **GATE sem registro** |
| 161 | `pulso_central_I3.ogg` (1 pico no pulso de autogestão) | **BLOQUEADO · GATE GDD §13.4** | idem item 5 do 161; mesmo arquivo é o I3 condicional do 163 item 6 | GATE + 163 | Só produzir se GATE permitir I3 | GATE |
| 162 | `tensao_floresta_alarme_loop.ogg`, `tensao_cidade_multidao_loop.ogg`, `tensao_industrial_forca_loop.ogg`, `tensao_delta_disputa_loop.ogg` (4 loops I2) | **BLOQUEADO · GATE herdado (células B)** + NAO-CRIADO | 162 §9: células B dependem do GATE do 161; sem decisão, fallback A+C é válido mas a camada de tensão “música” não entra | 160, 152–155, (161 p/ B), 165 ou CC0 item a item | Após GATE: gravar/curar componentes; sem GATE, manter só A+C e registrar | GATE do 161; vozes pt-BR dependem de 151/165 |
| 162 | `tensao_reconquista_campainha.ogg` (1 one-shot) + tabela de gatilhos estado→componente | NAO-CRIADO · gravação/download + documento | entregáveis 5–6 do 162; nenhum arquivo/tabela no repo além do briefing [EV local] | alarmes 148, 156 (legendas) | Curar/gravar toque distante; casar tabela às legendas-modelo | itens CC0 exatos não auditados [NV] |
| 163 | `central_sino_pulso.ogg`, `central_bandeiras_papel.ogg`, `central_aplauso_contido.ogg` (3) | **BLOQUEADO · GATE herdado (pulso final)** + NAO-CRIADO | 163 depende de 160/162/161-GATE + beds 152–155; 0 arquivos locais [EV local] | GATE (p/ I3), beds, sessão com gente real (165) ou CC0 item a item | Gravar sino de estrutura/bandeiras/aplauso com cessões; alinhar ataque a ±0,1 s do tick | GATE; disponibilidade de sino/grupo [NV] |
| 163 | `central_no_producao_assenta.ogg`, `central_no_comunicacao_cala.ogg`, `central_no_seguranca_acende.ogg` (3) | NAO-CRIADO · gravação/download | entregável 4 do 163 | beds 152–155 | Gravar/curar resolução diegética por Nó (motor/antena/painel) | itens [NV] |
| 163 | `central_convergencia_mixmapa.md` (mapa de mixagem do ciclo) | NAO-CRIADO · documento | entregável 5 do 163; inexistente no repo [EV local] | beds 152–155 aprovados | Escrever tabela de quais beds sobem/ordem/dB após os beds existirem | depende dos beds |
| 164 | `menu_titulo.ogg`, `lobby_sting.ogg`, `pospartida_vitoria.ogg`, `pospartida_derrota.ogg`, `creditos_cauda.ogg` (5) | NAO-CRIADO · encomenda/CC0-BY (módulo P2 opcional) | 164 é P2 pós-MVP; lobby não existe (sem rede), telas 207–218 dependentes; 0 arquivos [EV local] | 160, 165 (se encomenda), 166 (créditos) | Decidir fonte por peça (encomenda CC0/BY ou Incompetech CC BY); Jamendo/Standard fora por não transferir a forks | lobby inexistente; preços Jamendo/Incompetech [NV] (exclusão independe de preço) |
| 164 | tela “Créditos sonoros” gerada do manifesto + interruptor “Música de menu” | NAO-CRIADO · código/UI | entregáveis 6–7 do 164; nenhum código de áudio/créditos em `crates/` [EV local] | 166 (manifesto→kit) + telas 207–218 | Gerar tela do manifesto (nunca digitar à mão) e interruptor persistente | depende de 166 e das faixas |
| 165 | `docs/encomenda165/contrato-modelo.md` (contrato + cessão 4 camadas) | **IMPOSSIVEL-SEM-CONTRATO** — NAO-CRIADO · documento jurídico | `docs/encomenda165/` ausente [EV local]; sem revisão jurídica, sem assinatura | mapeamento de detentores (passo 1 do 165) | Mapear mestres/grupos reais, redigir contrato, revisão jurídica antes de assinar | nenhum detentor mapeado |
| 165 | `ficha-detentores.md` + `termo-consulta-sagrado.md` + ata OFELAŠ | NAO-CRIADO · documento/consulta | inexistentes [EV local]; repertório sagrado = vedado por padrão até resposta [NV consulta] | contato direto com detentores | Consulta prévia: pode? o que é vedado? como creditar? registrar | consulta não feita **[NV]** |
| 165 | masters de sessão (WAV fora do pacote) + derivados OGG por célula do 160 | NAO-CRIADO · gravação encomendada impossível sem contrato | nenhum take/derivado inventariável antes da contratação (165 §3 item 4–5); 0 áudios locais [EV local] | contrato assinado + pago + sessão + revisão dos detentores | Contratar → sessar por take com ficha → revisão OFELAŠ → OGG por célula | **contrato/valor/prazo [NV]**; GATE do 161 p/ células B |
| 166 | `kit-streamer/faixas/<slug>.md` (1 ficha por faixa embarcada) + `indice.csv` | NAO-CRIADO · documento — DEPENDE-DE-ARQUIVOS | `kit-streamer/` ausente [EV local]; Σ faixas embarcadas hoje = 0 (manifesto sem áudio) | faixas finais de 152–155 + 161–165 + manifesto 140 | Congelar faixas finais e gerar fichas do manifesto (nunca de memória) | faixas finais indefinidas |
| 166 | `kit-streamer/README.md`, `disputa-modelos.md`, snapshots datados por faixa | NAO-CRIADO · documento | idem; Audible Magic sem fonte primária verificada = [NV] (166 §9) | fichas por faixa | Escrever modelos (Content ID [EV] via FAQ Freesound/detentor; Audible Magic só genérico até doc oficial) | [NV] política Audible Magic |

## Detalhe 144 — as 24 habilidades (todas NAO-CRIADO)

Esqueleto comum a todas: cast → canaliza (só canalizantes) → completa →
interrompida (estalo 0,30 s, um arquivo só) → erro surdo (um arquivo só).
Nenhuma habilidade tem arquivo próprio de jingle. Status de todas:
`NAO-CRIADO`, dependem do esqueleto S1–S5 + arquétipo indicado; reusos
referenciam o ID dono (142/143/145/141/148) sem duplicar hash.

| Função/slot | Habilidade | Arquétipo | Canaliza? | Reuso-fonte |
|---|---|---|---|---|
| Intelectual Q | Discurso Inspirador | papel/voz de gesto | não (0,2 s) | 145 |
| Intelectual W | Propaganda | papel | não (0,5 s) | 145 |
| Intelectual E | Análise Materialista | impacto seco | não (0,3 s) | família impacto |
| Intelectual R | Plano Mestre | papel + leitura/prancheta | **sim (3 s)** | 145 + loop S2 |
| Artesão Q | Construir Barricada | martelo | **sim (1,5 s)** | 143 |
| Artesão W | Oficina de Campo | martelo leve + fecho | **sim (2 s)** | 143 |
| Artesão E | Armadilha Improvisada | armadilha | não (1 s, monta) | família armadilha |
| Artesão R | Sabotagem Estrutural | vapor/sabotagem | **sim (4 s)** | família vapor [NV] |
| Agitador Q | Ato de Vandalismo | impacto | não (0,2 s) | família impacto |
| Agitador W | Fuga pelas Sombras | roupa/sombra | não (0,3 s) | 141 |
| Agitador E | Espalhar Rumores | papel/sussurro | não (0,5 s) | 145 |
| Agitador R | Greve Geral | impacto coletivo → silêncio | não (0,5 s) | 148 |
| Camponês Q | Coleta Eficiente | coleta | não (0,2 s ativa) | 142 |
| Camponês W | Ferramentas Agrícolas | impacto ferramenta | não (0,2 s) | família impacto |
| Camponês E | Resiliência | (passiva: sem som de uso — **deliberado, não é arquivo faltante**) | passiva | — |
| Camponês R | A Revolta | impacto + passos | **sim (1 s)** | impacto + 141 |
| Guerreiro Q | Ataque Forte | impacto | não (0,4 s) | família impacto |
| Guerreiro W | Escudo de Milícia | escudo | não (0,3 s) | família escudo |
| Guerreiro E | Carga de Piquete | impacto + deslocamento | não (0,5 s) | impacto + 141 |
| Guerreiro R | Linha de Defesa | escudo fileira | **sim (1 s)** | família escudo + loop S2 |
| Mercantil Q | Escambo | escambo/moedas | não (0,5 s) | 142 |
| Mercantil W | Estabelecer Rotas Comerciais | escambo + tábua | **sim (2 s)** | 142 + 143 |
| Mercantil E | Monopólio Local | escambo/moedas | não (1 s) | 142 |
| Mercantil R | Boicote Geral | escambo cortado → alarme distante | **sim (1,5 s)** | 142 + 148 |

Contagem de conferência do briefing: 8 canalizantes com loop (Plano
Mestre, Barricada, Oficina, Sabotagem, Revolta, Linha de Defesa, Rotas,
Boicote) + 15 imediatas sem loop + 1 passiva sem som = **24** [EV — leitura].

## Detalhe 156 — as 24 linhas de legenda (texto canônico a virar JSON/código)

**Resposta direta à pergunta da auditoria:** sim — o 156 é o ID cujo
entregável primário **não é um `.ogg`**, e sim a tabela normativa
evento→assinatura→legenda, destinada a virar `legendas-eventos.json`
consumido em código pelo briefing 022 (barra de legendas). Ressalva:
não é o único artefato documental do bloco (140 manifesto/LICENSES,
157 scripts, 160 matriz, 163 mixmapa, 165 contrato e 166 kit também são
documentos a criar), mas é o único em que “documento-a-criar em
código/JSON” **é** o produto — os demais documentos acompanham arquivos
de áudio que em princípio viriam antes. Hoje: tabela existe só como
briefing; JSON = 0; consumo em `crates/cliente` = 0 [EV local].

As 24 linhas (texto exato pt-BR, §4 do 156): 1 `[alavanca — 1 de 3]` /
`[alavanca — 2 de 3]` · 2 `[alavancas concluídas]` · 3 `[alavancas
reiniciadas]` · 4 `[sincronia — 1 participante]` / `[sincronia — 2
participantes]` · 5 `[sincronia pronta]` · 6 `[gás lacrimogêneo —
tossindo]` · 7 `[estalo — habilidade interrompida]` · 8 `[sem Fôlego]`
· 9 `[coleta concluída]` · 10 `[estrutura concluída]` · 11 `[panfletos
ao vento]` · 12 `[a multidão silencia — súditos convertidos]` · 13
`[máquinas param]` · 14 `[alarme da fábrica]` · 15 `[apito-sino —
forças de segurança]` · 16 `[alarme — segundo aliado na ilha]` · 17
`[ilha convertida]` · 18 `[ilha reconquistada]` · 19 `[autogestão]` ·
20 `[moedas — troca concluída]` · 21 `[respiração pesada — Fôlego
baixo]` · 22 `[alto-falante: "…"]` (transcrição exata do 151) · 23
`[murmúrio de negociação]` · 24 `[partida — embarque]`. Todas dependem
das assinaturas de 150–155 e das automações do 157 existirem para ter
som correspondente; sem elas, as linhas ficam como texto órfão.

## Ordem concreta de destravamento (próximos passos, sem executar)

1. **140 primeiro:** aprovar schema do manifesto de áudio — bloqueia
   todos os downloads/gravações de 141–149/150–155 por desenho fail-closed.
2. **Downloads CC0 de menor atrito:** Kenney (RPG/Impact/Casino/Interface,
   páginas públicas CC0 [EV]; download final [NV] até execução manual
   registrada) alimenta 141, 142, 143, 144 (impacto) e 149 sem conta;
   Freesound exige conta [EV] e alimenta 141 (cascalho), 145 (papel),
   150 (respiração/tosse), 152 (floresta) som a som com snapshot de página.
3. **Gravações próprias com cessão:** respiração (141), estalo/erro
   (144/S4–S5), corda/assentamentos (143), alavancas (146/147), gás/
   tosse/baque (147), aplauso (148/163) e, em bloco maior, vozes pt-BR
   (151) das quais dependem 153, 155 e o murmúrio do 162.
4. **Código de mix (157/145/148/160):** `medir.sh`/`normalizar.sh`,
   buses e ducking só têm o que medir/mixar depois dos passos 2–3;
   nenhum dos três existe hoje, nem os arquivos nem o código.
5. **Decisão de GATE (161):** registrar (A) emenda ao GDD §13.4 ou
   (B) módulo pós-MVP desligável antes de qualquer take de pulso —
   sem isso, 161/162(B)/163(I3) permanecem bloqueados por desenho.
6. **165:** mapear detentores → consulta OFELAŠ → contrato revisado →
   sessão paga → revisão → derivados por célula do 160. Sem contrato,
   percussão de tradição não entra (nem por biblioteca).
7. **166 fecha por último:** kit por faixa gerado do manifesto quando
   as faixas finais de 152–155/161–165 estiverem congeladas.
