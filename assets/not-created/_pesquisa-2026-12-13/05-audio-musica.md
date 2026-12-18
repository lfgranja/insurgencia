# 05 — Áudio/música (fatias 140–166): pesquisa ao vivo 13/12/2026

> Subagente de pesquisa **ÁUDIO/MÚSICA** do Insurgência (13/12/2026). Escopo:
> único arquivo editável é este. **Nenhum áudio foi baixado, gerado ou
> escutado** nesta sessão; nenhum outro arquivo do repo foi editado.
> Base de leitura: `docs/research/2026-12-12-assets-insurgencia.md` §§5, 6 e
> 13 item 7; `assets/not-created/140-166__nao-criados-audio-musica.md`
> (auditoria de 12/12/2026 integralmente lida). Rótulos: **[EV]** = verificado
> ao vivo em fonte primária (ou no repo local) em 13/12/2026, com URL; **[NV]**
> = não verificado — não usar como fato. Isto não é parecer jurídico.

## 1. Estado local rechecado em 13/12/2026 — divergência material vs. 12/12

A auditoria de 12/12/2026 registrou **zero** arquivos de áudio e manifesto
com 0 linhas de áudio [EV local em 12/12]. Rechecagem em 13/12/2026 encontra
**7 arquivos `.ogg` presentes, porém não integrados nem auditados** [EV local,
`find assets tools -iname '*.ogg'…` + `ls`/`ffprobe` em 13/12/2026]:

| Arquivo (em `assets/modulos/insurgencia-vanilla/audio/`) | Duração (ffprobe) | Formato | Manifesto (`assets/manifest.json`) |
|---|---|---|---|
| `sfx-ui-clique.ogg` (4.071 B, 12/12 18:18) | 0,080 s | Ogg Vorbis, mono, 44,1 kHz | id `audio_146_sfx_ui_clique`, `estado: final`, `licenca_spdx: MIT`, `fonte_url: null`, `loudness: -1.5`, `verificacao` toda `null` |
| `sfx-coleta-materiais.ogg` (4.586 B) | 0,280 s | idem | id `audio_141_sfx_coleta_materiais` (≠ 142 do catálogo) |
| `sfx-construir-barricada.ogg` (4.622 B) | 0,300 s | idem | id `audio_142_sfx_construir_barricada` (≠ 143/144 do catálogo) |
| `sfx-ataque-forte.ogg` (4.361 B) | 0,250 s | idem | id `audio_143_sfx_ataque_forte` (arquétipo é do 144) |
| `sfx-alavanca-acionar.ogg` (4.278 B) | 0,200 s | idem | id `audio_144_sfx_alavanca_acionar` (≠ 146 do catálogo) |
| `sfx-sincronia-pulso.ogg` (4.756 B) | 0,350 s | idem | id `audio_140_sfx_sincronia_pulso` (140 é manifesto/schema) |
| `sfx-gas-lacrimogeneo.ogg` (9.280 B) | 0,600 s | idem | id `audio_145_sfx_gas_lacrimogeneo` (≠ 147 do catálogo) |

Leitura correta para o planejamento:

- Os 7 arquivos têm *timestamp* de **12/12/2026, 17:52–18:18** — posteriores
  ao inventário da manhã de 12/12 [EV local]. Estão **untracked**
  (`git status --porcelain` = `?? assets/manifest.json` e
  `?? …/audio/`) [EV local, 13/12/2026].
- São **singletons**, não pools: o catálogo pede pools (`01..04`), variantes
  por pitch, loops de 45–60 s, stems e vozes. Um arquivo por família não fecha
  nenhuma fatia (ver §5).
- **Origem [NV]:** `fonte_url: null`, `autor: "Insurgencia"`, `licenca_spdx:
  MIT` e nenhuma escuta/auditoria nesta sessão — não se pode afirmar se são
  síntese, gravação, derivados CC0 ou placeholder. `estado: final` no
  manifesto **não** é evidência de aprovação: `verificacao.em_engine`,
  `aprovado_por` etc. estão todos `null` [EV local].
- **Código: zero consumo.** `grep -rn 'AudioPlayer|bevy_audio|PlaybackSettings|
  AudioSink|\.ogg|sfx-' crates/` = 0 matches em 13/12/2026 [EV local]. Os 7
  `.ogg` não são carregados pelo cliente hoje (o único `AssetServer.load` do
  cliente continua sendo a fonte TTF, conforme auditoria de 12/12).
- Artefatos derivados continuam **inexistentes**: `tools/audio/`,
  `docs/encomenda165/`, `kit-streamer/`, qualquer `legendas*` fora dos
  briefings [EV local, 13/12/2026].

Conclusão local: a afirmação de 12/12 "áudio presente: zero" está
**superada quanto à existência de arquivos**, mas permanece verdadeira
quanto a *áudio usable/integrado*: 0 loaders, 0 verificações em-engine,
0 pools completos, 0 loops/beds, 0 vozes, 0 música. Tratar os 7 como
**NAO-CRIADO · singleton não-auditado** até escuta + QA + reconciliação de ids.

## 2. Formato de entrega — OGG Vorbis confirmado no pin 0.20.1

- **[EV]** `AudioLoader` do `bevy_audio 0.20.1` (docs.rs, 13/12/2026,
  https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html):
  *"The feature `bevy/vorbis` enables loading from `.ogg` files and is enabled
  by default. Other file extensions can be loaded from with additional
  features: `.mp3` with `bevy/mp3`, `.flac` with `bevy/flac` (…),
  `.wav` with `bevy/wav` (…)"*. Ou seja: **entrega do Insurgência = `.ogg`
  Vorbis**; WAV fica como master fora do pacote (síntese 12/12 §0.3/§5) e
  mp3/flac/wav embarcados exigiriam ligar feature extra — não fazer sem
  decisão explícita.
- Especificação de entrega mantida da síntese de 12/12 §5 [EV — leitura]:
  one-shots mono 96–128 kbps; loops estéreo 128–160 kbps; pico verdadeiro
  ≤ −1 dBTP. Os 7 singletons locais estão a ~86 kbps mono 44,1 kHz [EV local
  via `ffprobe`/`file`], dentro da classe "one-shot", mas isso não valida
  timbre nem loudness (campo `loudness: -1.5` é **declaração**, sem medição
  anexada).

## 3. Loudness — EBU R128 / `loudnorm` (FFmpeg), alvo do projeto vs. defaults

- **[EV]** Filtros FFmpeg, docs oficiais (13/12/2026,
  https://ffmpeg.org/ffmpeg-filters.html §8.97 `loudnorm` e §20.10
  `ebur128`): `loudnorm` implementa *"EBU R128 loudness normalization"* com
  modos linear (2 passes) e dinâmico (1 pass), com alvos **I** (integrated
  loudness, default **−24**), **LRA** (loudness range, default **7.0**) e
  **TP** (true peak máximo, default **−2.0** tétrade: range −9…0). O scanner
  `ebur128` mede M/S/I/LRA e, com `peak=true`, o true-peak por oversampling;
  seu alvo visual default é **−23 LUFS**, *"as specified by EBU R128"*.
- **Tradução para o Insurgência:** o teto do projeto (≤ −1 dBTP, síntese
  12/12 §§5/11.2) **não** é o default do filtro. A normalização dos beds/loops
  (fatia 157, `medir.sh`/`normalizar.sh` ainda inexistentes [EV local]) deve
  passar `TP=-1` (ou mais baixo) explicitamente e registrar I/LRA/TP medidos;
  usar o default `TP=-2` por acidente muda o teto silenciosamente.
- **[NV]** Valor-alvo de LUFS integrado por categoria (bed vs. one-shot vs.
  voz) **não** está fixado nas fontes lidas — EBU R128 broadcast (−23 LUFS)
  é referência de medição, não prescrição automática para jogo interativo.
  Fixar os alvos é decisão do ciclo 157, não desta pesquisa.
- Reversão linear→dinâmica quando o ganho estoura o TP é comportamento
  documentado do filtro (conditions de `linear=true`); o script 157 deve
  registrar o modo efetivo por arquivo, como já pede o briefing 157.

## 4. Acessibilidade sonora — WCAG 2.2 SC 1.2.x (piso, não teto)

- **[EV]** WCAG 2.2 é Recomendação W3C de 12/12/2024
  (https://www.w3.org/TR/WCAG22/, versão versionada
  https://www.w3.org/TR/2024/REC-WCAG22-20241212/, fetch em 13/12/2026). A
  diretriz **1.2 Time-based Media** contém: **1.2.1** Audio-only/Video-only
  (prerecorded) — alternativa equivalente (A); **1.2.2** Captions
  (prerecorded) — legendas para áudio sincronizado (A); **1.2.3** Audio
  Description ou alternativa de mídia (A); **1.2.4** Captions (live) (AA);
  **1.2.5** Audio Description (prerecorded) (AA); 1.2.6–1.2.9 (AAA).
  A definição normativa de *captions* inclui **áudio não-fala** necessário
  para entender a mídia; e **1.4.2 Audio Control** (A) exige pausar/parar ou
  controlar volume de áudio automático >3 s independentemente do volume do
  sistema.
- **Aplicação ao Insurgência (decisão do projeto, síntese 12/12 §§5.2/6):**
  todo evento sonoro com informação de gameplay precisa de assinatura sonora
  **+ legenda textual + redundância visual** (barras 156), de modo que
  desligar/mutar o áudio não remova informação. WCAG é norma de conteúdo web;
  num jogo nativo ela funciona aqui como **piso analógico adotado pelo GDD**,
  não como obrigação legal automática — registrar assim, sem alegar
  "conformidade WCAG" do cliente [NV conformidade; nenhum cliente de áudio
  existe para auditar].
- Consequência prática já especificada nos briefings e mantida: ducking de
  vozes na conversão (145), silêncio de sabotagem (148/154) e estalo de
  interrupção (144/S4) são **eventos legendáveis**, não arquivos — ver
  `[a multidão silencia por 2 s]`, `[máquinas param]`,
  `[estalo — habilidade interrompida]` (156, 24 linhas).

## 5. Fontes primárias — licença por fonte e veredito para o pacote FOSS

Política do projeto (síntese 12/12 §0.4, **sem mudança material** em
13/12/2026): aceitar **CC0 / CC BY com crédito preservado** (+ obra original
com cessão escrita p/ FOSS/forks); **rejeitar** no pacote distribuído CC BY-SA,
qualquer `-NC`, qualquer `-ND`, FMA-Limited, assinaturas pagas não
transferíveis a forks, BBC e WAV bruto redistribuído de Sonniss/99Sounds.
Toda aquisição exige snapshot datado da página do detentor + hash no
manifesto (140), arquivo a arquivo.

| Fonte / URL primária (fetch 13/12/2026) | Regra verificada | Veredito p/ Insurgência |
|---|---|---|
| **Freesound FAQ** — https://freesound.org/help/faq/ **[EV]** | Licença **por som**, escolhida pelo uploader entre três atuais: **CC0** ("zero"), **CC BY** ("attribution"), **CC BY-NC** ("attribution noncommercial"); existe ainda legado **Sampling+** de sons antigos, que a CC aposentou/retirou da recomendação mas o Freesound não pode relicenciar por conta própria. Tabela de remix da FAQ: som BY **não** pode virar CC0; BY→BY exige atribuir autor original (e, em cadeia, todos). Download: *"first make sure you are logged into your registered account"* + botão na página do som. Há painel de **preferências de IA generativa do uploader (jul/2026)** sobre a licença — preferência declarada sobre treino de GenAI, não altera o badge CC do som. | Fonte principal de one-shots/ambientes **só com filtro CC0/CC BY por som**, excluir BY-NC e Sampling+. **Conta Freesound é bloqueador real** (login p/ baixar) — fluxo manual por som com snapshot §9 da fatia 141. Master = arquivo original baixado (sem transcodificação do site) [EV FAQ]. |
| **Wikimedia Commons — Licensing** — https://commons.wikimedia.org/wiki/Commons:Licensing **[EV]** | Commons só aceita conteúdo livre: licença deve permitir **republicação, derivados, uso comercial, perpétua e irrevogável**; proíbe NC, uso só-Wikimedia, fair use. Licenças CC bem-vindas incluem CC0, CC BY e **CC BY-SA**; BY-NC figura como não-aceita. A licença de cada arquivo consta na **página de descrição do arquivo** e é responsabilidade do reutilizador verificá-la. | Commons é repositório verificável **arquivo a arquivo**, não licença em bloco. **[EV]** aceita BY-SA, mas a **política do Insurgência rejeita BY-SA no pacote** (derivado SA × forks/DRM — síntese §0.4): divergência de política, não contradição. Para música, conferir as **duas camadas** (composição × gravação/performance) + território. |
| **Commons — Free media resources/Music** — https://commons.wikimedia.org/wiki/Commons:Free_media_resources/Music **[EV]** (página editada em 26/11/2026) | Lista curada: **Musopen** (gravações clássicas sob várias CC/domínio público; download exige conta; conta gratuita limitada — ver Musopen abaixo); **FMA** (nem tudo é livre; usar filtro avançado de licenças); **Openverse** (busca em Commons/Jamendo/**Freesound**); **Internet Archive Open Source Audio** com alerta *"Licensing is mostly unclear"* [EV]; **Jamendo/ccMixter** com alerta de migração p/ licenciamento pago e busca de licença inviável [EV]; **FreePD marcado como link morto/site encerrado desde 2025** [EV]. | Útil como **roteiro de busca**, nunca como prova de licença. Excluir IA-unclear, Jamendo/ccMixter sem cessão escrita, FreePD (morto). Openverse → voltar à página de origem do som e snapshotar lá. |
| **Free Music Archive — License Guide** — https://freemusicarchive.org/License_Guide **[EV]** | Licença é **por faixa**, escolhida pelo artista; a FMA **não possui** os direitos nem pode conceder/alterar licenças. CC0/BY: uso comercial e derivado com crédito. **BY-SA**: derivado sob a mesma licença. **BY-ND**: *"Syncing a track to video/moving images constitutes a derivative work, which is prohibited"* [EV] — loop/sync em jogo é derivado. **BY-NC** (e variantes): sem uso comercial, incl. fundraising/promoção mesmo sem fins lucrativos. **FMA-Limited** (retirada, só download pessoal): *"No video, no redistribution, no broadcast/podcast"* [EV]. Crédito completo = título + autor + fonte + licença. | Só **CC0/BY por faixa**, com as 4 camadas conferidas (síntese §6). BY-ND/BY-NC/FMA-Limited e "royalty-free" pago via parceiro = fora do pacote público. Guardar URL da faixa + texto da licença no snapshot (140). |
| **Incompetech (Kevin MacLeod)** — Licenses https://incompetech.com/music/royalty-free/licenses/ + FAQ https://incompetech.com/music/royalty-free/faq.html **[EV]** | Página de licenças expõe duas vias: **Creative Commons — Free** (sem custo, **credit required**, créditos gerados p/ copiar) e **Standard License** (paga via PayPal, PDF por títulos selecionados, para quando crédito é impossível/indesejado) [EV fetch 13/12]. FAQ: formato exato de crédito `Title Kevin MacLeod (incompetech.com) / Licensed under Creative Commons: By Attribution 4.0 / URL`; em jogos, crédito tipicamente na **tela de Créditos nas configurações**; música é copyrighted (**não é domínio público**), mas licenciada sob CC BY 4.0; monetização/streaming permitidos com crédito [EV FAQ]. | Uso válido **somente na via CC BY 4.0 com crédito exato gerado do manifesto** (164/166), típico p/ menu/lobby P2 — nunca como "trilha neutra" sem crédito visível. Via **Standard paga [NV preço/cláusulas]**: licença paga não se transfere a forks do FOSS (política §0.4) → fora do pacote distribuído. A página de licenças é JS (catálogo não expôs preço no fetch) — preço/cláusula fina **[NV]**. |
| **Musopen** — FAQ https://musopen.org/faq/ e Music https://musopen.org/music/ — **fetch direto 403** em 13/12/2026; conteúdo da página primária recuperado via **índice de busca** da mesma URL + corroboração na página Commons/Music acima **[EV-indice]** | Direitos musicais são **dois** (composição × performance/gravação): uma composição em domínio público pode ter gravação protegida e vice-versa. Quem sobe declara que composição **e** gravação estão em domínio público, mas a Musopen *"does not review music uploaded by users"* e **não garante** o status — o usuário deve avaliar independentemente [EV-indice]. Acesso: conta **Lite gratuita = 5 downloads/dia**; **Member $55/ano** = downloads ilimitados + lossless [EV-indice; Commons/Music confirma "Download requires account… 5 files per day"]. | Para o Insurgência: repertório/partitura = **referência e estudo**; gravação Musopen **não entra no pacote** sem auditoria própria das camadas (composição, performance, fonograma, território) e snapshot por item. É a mesma conclusão da síntese §6 ("Musopen só partitura/estudo"), agora com o motivo primário explícito: declaração do uploader ≠ garantia. |
| **99Sounds** — https://99sounds.org/license/ **[EV]** | Arquivos "royalty-free" p/ projetos pessoais/comerciais, modificar permitido (incl. games), **atribuição não obrigatória**. **Proibição:** não vender nem **redistribuir (mesmo de graça)** os arquivos *"on their own or as a separate attachment"*; proibidos também "noise apps"/sleep-apps [EV]. Não é licença CC: é licença proprietária do site, sem sublicença a terceiros. | Pode ser fonte de **master externo** (síntese §5/§13.7: ficheiro-a-arquivo, WAV fora do repo), mas **WAV/OGG bruto no repo público = redistribuição como anexo**, incompatível com fork FOSS. Na prática: fora do pacote distribuído; só entra derivado incorporado ao jogo se o ciclo 140 registrar a cadeia completa sem redistribuir o bruto — **[NV] enquadramento fino**, preferir CC0/BY. |
| **BBC Sound Effects / RemArc** — https://sound-effects.bbcrewind.co.uk/licensing (+ FAQ) — **fetch direto retornou só o título**; texto obtido via **índice de busca** da própria página primária **[EV-indice]** | Licença RemArc: uso permitido apenas **não-comercial pessoal/de pesquisa** e **educação formal** (aluno/corpo docente); entre os usos vedados constam promoção de pornografia/armas, discurso de ódio e **campanha política/social** [EV-indice]. Uso comercial, sem fins lucrativos organizado, governamental, mineração de texto/dados ou treino de IA exige permissão prévia, possivelmente paga; licenciamento comercial de SFX opera via Pro Sound Effects ("Buy sound") [EV-indice]. | **Fora do pacote, sem exceção de "é FOSS/não-comercial":** jogo distribuído com tema político-social não se enquadra no uso pessoal/educacional da RemArc, e redistribuir SFX BBC num repo contrariaria a licença. Uso admissível: escuta de referência/moodboard interno, sem embarcar arquivo. |
| **Sonniss #GameAudioGDC** — https://sonniss.com/gdc-bundle-license **[EV]** | **Versão 2.0, vigente desde 27/08/2026** (a versão do dia do download governa; nunca retroativa) [EV]. Direitos: usar em projetos ilimitados vitaliciamente, modificar, uso pessoal/comercial **sem atribuição**, sincronizar no projeto (games inclusos), projeto acabado pode ser compartilhado/vendido. **Restrições:** não distribuir/publicar/sublicenciar os SFX *"as sound effects"* — sozinhos, em biblioteca/sample pack/SDK/template — modificados ou não; **proibição expressa de treino de IA** com os sons; lei inglesa [EV]. | Mesmo desenho do 99Sounds, mais explícito: o jogo compilado pode incorporar, mas **o repo FOSS com `.ogg` soltos = distribuir SFX como SFX**, e fork/rebuild exigiria sublicença que a Sonniss veda. Logo: fora do pacote público (masters externos + manifesto não transferem direito ao fork) — exatamente o alerta da síntese §13.7, agora com a v2.0/2026 em vigor. |
| **Kenney (áudio)** — https://kenney.nl/support **[EV]** | *"all game assets on the asset pages are public domain licensed (CC0). You're free to use them, even in commercial projects"*; **atribuição não é obrigatória** [EV]. Páginas de packs (Impact/UI/RPG etc.) exibem selo CC0 no download (auditoria de 12/12 [EV]). | Fonte de menor atrito p/ 141/142/143/144-impacto/149. **Download final sem conta: [NV]** — ordem desta sessão proíbe baixar; afirmar sem teste seria extrapolação (idem 12/12). Snapshot da licença do pack + hash por arquivo derivado seguem obrigatórios (140). |

## 6. Catálogo que CONTINUA não-criado (fatias 140–166)

Planejado (auditoria 12/12, por linhas dos briefings): **~176–182 arquivos**
distintos + documentos/scripts/código. Presentes: **7 singletons** de §1
(um por família, não-auditados, não carregados) = **nenhuma fatia completa**.
Status por fatia (resumo fiel do catálogo 140–166; detalhe linha a linha
naquele arquivo):

| Fatia | Conteúdo | Status em 13/12/2026 |
|---|---|---|
| 140 | Manifesto de áudio (schema, snapshots por som, REUSE) | **NAO-CRIADO** (schema) — manifesto hoje tem 7 linhas de singleton com `fonte_url: null` e ids divergentes do catálogo [EV local]; snapshots datados por som: 0 |
| 141 | Passos terra/pedra/madeira/poça/lama (pools), roupa, respiração Fôlego-baixo | **NAO-CRIADO** (pool 0/23; 1 singleton `coleta` ≠ passos) |
| 142 | Coleta Materiais/Suprimentos/Ouro (9) + fechou/esgotado (2) | **NAO-CRIADO** (1 singleton não-auditado; pools de timbre: 0) |
| 143 | Martelo/serra/madeira-ranger (10) + corda/assentamentos (3) | **NAO-CRIADO** (pool 0) |
| 144 | Esqueleto S1–S5 das 24 habilidades + 6 arquétipos (29–35 novos) | **NAO-CRIADO** (todas as 24 habilidades sem arquivo mapeado em código; 1 singleton `ataque` não cobre o arquétipo) |
| 145 | Papel (5) + ducking de conversão (mix) | **NAO-CRIADO** (arquivos 0; ducking é código — grep áudio = 0) |
| 146 | Alavanca 1/2/3 + confirmação + erro-reset (5) | **NAO-CRIADO** (1 singleton vs. tríade pitch +0/+2/+4) |
| 147 | Sincronia (4) + gás hiss/tosse/baque (4) | **NAO-CRIADO** (1 singleton cada não fecha tríade nem as 4 gravações de gás) |
| 148 | Alarmes industriais (3), swell de conversão, pulso de autogestão, aplauso contido, sabotagem→0 por mix | **NAO-CRIADO** (itens CC0 **[NV]**; aplauso exige gravação) |
| 149 | UI clique/foco/volta/abrir (4) + reusos de erro/compra | **NAO-CRIADO** (1 singleton `ui-clique` vs. 4; reusos de 144/142 ainda não existem como famílias) |
| 150 | Esforço/respiração/tosse de vozes curtas (15) | **NAO-CRIADO** (curadoria Freesound por item: 0 downloads) |
| 151 | Murmúrio pt-BR Delta (2 loops) + alto-falante (3) + roteiro | **NAO-CRIADO** (gravação pt-BR com cessões: 0; banco estrangeiro vedado por desenho) |
| 152–155 | Beds/loops Floresta, Cidade, Industrial, Delta, Central, Embarque (P0 manhã/dia + P2 noite) | **NAO-CRIADO** (0 loops; itens urbanos/fabris/Central **[NV]** item a item; bed Delta = produção original BR) |
| 156 | `legendas-eventos.json` (24 linhas evento→legenda) | **NAO-CRIADO** (tabela existe como briefing; JSON/código: 0) [EV local] |
| 157 | `medir.sh`, `normalizar.sh`, buses master/ambiente/vozes/sfx/ui + automações | **NAO-CRIADO** (`tools/audio/` inexistente [EV local]; nenhum arquivo medido além dos 7 singletons sem relatório anexado) |
| 160 | Matriz contexto×camada executável + roteamento por volume (fade 2 s) | **NAO-CRIADO** (nenhum bed A existe; grep áudio em `crates/` = 0) |
| 161 | Pulso percussivo de trabalho (9 stems B, I1–I3) | **BLOQUEADO · GATE GDD §13.4** + NAO-CRIADO (ver §7.4) |
| 162 | Loops de tensão por estado (4) + campainha de reconquista | **BLOQUEADO herdado** (células B do GATE) + NAO-CRIADO |
| 163 | Ilha Central: sino/papel/aplauso (3) + resolução por Nó (3) + mixmapa | **BLOQUEADO herdado** (I3/pulso) + NAO-CRIADO |
| 164 | Temas/stings menu-lobby-pós-partida-créditos (5, P2 opcional) | **NAO-CRIADO** (módulo pós-MVP; lobby/rede inexistem; fontes Incompetech BY ou encomenda) |
| 165 | Percussão de cultura viva BR por encomenda (masters + derivados) | **IMPOSSIVEL-SEM-CONTRATO** (`docs/encomenda165/` ausente [EV local]; nenhum mestre mapeado/consultado) |
| 166 | Kit do streamer: ficha por faixa + índice + modelos de disputa | **NAO-CRIADO · DEPENDE-DE-ARQUIVOS** (`kit-streamer/` ausente [EV local]; Σ faixas finais = 0) |

Detalhe das 24 habilidades do 144 e das 24 legendas do 156: ver tabelas do
catálogo 140–166 (todas **NAO-CRIADO**; Resiliência/Camponês-E é passiva e
deliberadamente sem som de uso — não é arquivo faltante).

## 7. Bloqueios (o que precisa acontecer antes de qualquer download/take)

1. **Conta Freesound [EV].** Download exige login em conta registrada
   (FAQ) [EV, URL §5]. Sem conta, 141-cascalho, 145-papel,
   150-respiração/tosse e 152-floresta ficam travados. Fluxo correto:
   conta → download manual som a som → snapshot datado da página/licença →
   hash → linha no manifesto (140) → só então copiar/fatiar. Preferências de
   IA do uploader (jul/2026) devem ser anotadas no snapshot, embora o uso em
   jogo não seja treino de IA [EV FAQ].
2. **Schema do manifesto + reconciliação dos 7 singletons (140).** As 7
   linhas atuais têm ids divergentes do catálogo, `fonte_url: null` e
   `verificacao` nula [EV local]. Antes de declarar qualquer um "final":
   escutar, medir (ebur128/loudnorm), confirmar origem/licença, corrigir ids
   ou aposentar os arquivos. Sem schema aprovado, nenhum download novo entra
   (fail-closed do briefing 140).
3. **Gravação própria com cessão escrita (voz/Foléia pt-BR).** Itens que
   **não** podem ser resolvidos só com banco CC0: respiração/tosse com cessão
   de voz (141/147/150), estalo mecânico e erro surdo (144/S4–S5),
   corda/assentamentos (143), clique de alavanca/sincronia preferencial
   (146/147), hiss/baque de gás (147), aplauso contido (148/163), e em bloco:
   murmúrio de negociação + alto-falante **em pt-BR** (151), do qual dependem
   153 (rua), 155 (Delta) e o murmúrio de tensão do 162. Multidão estrangeira
   de banco **não** é "neutra" (síntese §5.1). Cessão = termo específico
   "voz/foley para jogo FOSS", arquivado fora do pacote com referência no
   manifesto.
4. **Emenda ao GDD §13.4 (GATE das fatias 161–163).** O pulso percussivo é
   trilha externa não-orquestral: a síntese 12/12 §6 o classifica como
   **zona cinzenta** que exige emenda explícita ao §13.4 **ou** módulo
   pós-MVP desligável. O campo "Decisão de GATE" do briefing 161 está vazio
   [EV — leitura 12/12, sem registro novo em 13/12]. **Nenhum take de 161
   antes da decisão escrita (A) emenda ou (B) módulo desligável**; 162 (células
   B) e 163 (I3) herdam o bloqueio.
5. **Encomenda de percussão BR (165) sem contrato = impossível.** Maracatu/
   frevo/congada só por mestres reais mapeados, consulta prévia (repertório
   sagrado vedado por padrão), contrato revisado juridicamente, cachê,
   sessão paga, revisão dos detentores e cessão das 4 camadas
   (composição, performance, fonograma, imagem/divulgação) em CC0/BY
   transferível a forks [EV — desenho do briefing 165 na síntese §6].
   `docs/encomenda165/` inexistente [EV local]: nenhum detentor mapeado.
   Biblioteca de "tambor genérico" **não** substitui.
6. **Código de cliente/mix (157/160 + ducking 145/148).** Buses, fades
   (padrão: cruzamento por volume 2 s da síntese §6), ducking de conversão e
   corte de sabotagem são Rust no cliente espelho — hoje 0 referências de
   áudio em `crates/` [EV local]. Sem esse código (e sem spike na 0.20.1
   pinada), nem os 7 singletons são tocados.
7. **Scripts de medição/normalização e legendas (157/156).** `tools/audio/`
   inexistente; `legendas-eventos.json` inexistente [EV local]. Ordem:
   arquivos → medir (`ebur128`) → normalizar só beds/loops (`loudnorm`
   2 passes com TP explícito) → JSON de legendas gerado da tabela 156 →
   consumo em código. Áudio nunca entra em `sim`/hash determinístico
   (síntese §6) — é apresentação do cliente.

## 8. Ordem concreta de destravamento (sem executar aqui)

1. **140:** aprovar schema; auditar/reconciliar (ou aposentar) os 7
   singletons — escuta cega, medição, origem, ids.
2. **Downloads de menor atrito:** Kenney CC0 [EV licença; **[NV]** clique
   final] → 141/142/143/144-impacto/149; Freesound com conta [EV] → 141
   cascalho, 145 papel, 150 vozes curtas, 152 floresta — sempre por som,
   CC0/CC BY, snapshot + hash antes da cópia.
3. **Sessões próprias com cessão:** núcleo de foley (141 respiração, 143
   corda, 144 S4/S5, 146/147 cliques, 147 gás) e bloco de vozes pt-BR (151).
4. **Beds 152–155** a partir de CC0 item a item (Floresta/Cidade/Industrial)
   ou montagem original documentada (Delta camada 1 BR).
5. **157 + 156 + 160:** medir/normalizar, gerar legendas, implementar
   buses/ducking/fades e roteamento — só sobre arquivos medidos.
6. **Decisão de GATE (161):** (A) emenda GDD §13.4 ou (B) módulo pós-MVP
   desligável, **por escrito**, antes de qualquer stem B/I3 (161–163).
7. **165:** mapear detentores → consulta → contrato → sessão paga → revisão
   → derivados por célula. Sem contrato, percussão de tradição não entra.
8. **164/166 fecham por último:** temas P2 só com fonte que transfira a
   forks (CC BY com crédito gerado do manifesto ou encomenda CC0/BY);
   kit do streamer gerado das fichas finais, nunca de memória.

## 9. Divergências vs. 12/12/2026 (síntese e auditoria 140–166)

1. **Local (material):** 12/12 registrou 0 `.ogg` e manifesto sem áudio;
   em 13/12 há **7 `.ogg` + 7 linhas de manifesto** (12/12 17:52–18:18,
   untracked) [EV local]. Porém: código continua com 0 loaders, verificação
   em-engine `null`, pools/loops/vozes/música = 0. Corrigir qualquer texto
   "categorias de áudio integralmente vazias" para "7 singletons presentes,
   não integrados/auditados".
2. **Ids divergentes [EV local]:** manifesto usa 140–146 para famílias que o
   catálogo atribui a 141–150 (ver tabela §1). Reconciliar no ciclo 140 —
   não canonizar os ids atuais.
3. **Sonniss [EV]:** versão **2.0 de 27/08/2026** com regra "versão do dia do
   download governa", proibição expressa de treino de IA e vedação de
   distribuição como SFX — detalhes além do rótulo "restritiva" de 12/12.
4. **Freesound [EV]:** FAQ atual (©2026) explicita o trio corrente
   CC0/CC BY/CC BY-NC, o legado Sampling+ ainda presente em sons antigos, a
   tabela de remix (BY→CC0 proibido) e o **painel de preferências GenAI de
   jul/2026** — nada disso estava na síntese de 12/12; o núcleo (licença por
   som, conta p/ baixar) está **confirmado sem mudança**.
5. **Commons/Music [EV]:** página editada em 26/11/2026 marca **FreePD como
   encerrado desde 2025 (link morto)** e reforça alertas de licença incerta
   (Internet Archive) / migração a pago (Jamendo/ccMixter). Não citar FreePD
   como fonte viva.
6. **Musopen [EV-indice] vs. [NV direto]:** em 13/12 os fetches diretos a
   `/faq/` e `/music/` retornaram **403**; o conteúdo foi obtido pelo índice
   da página primária e corroborado pela Commons/Music. Tratar preço/limites
   (Lite 5/dia, Member US$55/ano) como evidência de índice a reconfirmar com
   fetch direto na sessão de aquisição — não como [EV] pleno.
7. **BBC [EV-indice] vs. [NV direto]:** fetch direto à página de licenciamento
   retornou apenas o título; o texto RemArc (pessoal/pesquisa + educação
   formal; comercial/IA mediante permissão paga via Pro Sound Effects) veio
   do índice da URL primária. Substância **inalterada** vs. 12/12, mas a
   vedação específica a campanha política/social [EV-indice] reforça a
   exclusão para este jogo.
8. **Incompetech [EV]:** a página de licenças é majoritariamente JS; o
   detalhe operacional (formato exato de crédito CC BY 4.0, créditos em
   settings p/ jogos, Standard pago p/ uso sem crédito) foi confirmado na
   **FAQ** primária. Preço e cláusulas finas da Standard seguem **[NV]** —
   exclusão do pacote público independe de preço (não transfere a forks).
9. **Kenney [EV]/[NV]:** suporte confirma CC0 + atribuição não obrigatória,
   sem mudança; clique final de download continua **[NV]** (sessão proibida
   de baixar), idem auditoria de 12/12.
10. **Padrões [EV]:** WCAG 2.2 vigente é a REC de 12/12/2024 com 1.2.1–1.2.9
    estáveis; `loudnorm` default TP=−2 ≠ teto do projeto (−1 dBTP) — os
    defaults do filtro devem ser sobrescritos explicitamente no 157.
    **Nenhuma mudança material** na política de licenças (CC0/CC BY; fora
    SA/NC/ND/FMA-Limited/BBC/Standard pago/raw Sonniss-99Sounds).

---

*Fim. Próximo passo sugerido (sem executar aqui): ciclo SDD "fundação de
áudio P0" começando pelo item 140 (schema + auditoria dos 7 singletons),
antes de qualquer download — fatias 140–166 permanecem integralmente
NAO-CRIADO como catálogo, com os bloqueios da §7 registrados.*
