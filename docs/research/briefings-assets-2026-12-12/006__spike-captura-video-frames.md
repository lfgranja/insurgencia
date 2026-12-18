# 006 — Spike: captura de frames p/ vídeo (screenshot × headless determinístico)

> Base: síntese §§0.3, 9, 11–13 + GDD §14.1 (vídeo **fora** do cliente). Verificação web ao vivo em 12/12/2026, só primárias (docs.rs Bevy 0.20.1): **[EV]** com URL; **[NV]** quando o fetch não confirmou.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 006__spike-captura-video-frames |
| Asset (pt-BR) | Spike de captura de frames para vídeo offline: dump de `Screenshot` por frame → sequência de PNGs → encode FFmpeg, incluindo caminho headless (*headless* = sem janela/GPU de exibição) determinístico |
| Categoria | fundação |
| Onda de criação | bloco 003–007 |
| Prioridade | P0 |
| Depende de (IDs) | 003 |
| Bloqueia (IDs) | 220–239 (vídeo/motion); screenshots mestres e key art derivada de frame (178–189); pacotes de distribuição que consomem captura (240–254) |
| Impacto no jogador | indireto: define trailer/teasers/devlogs futuros; captura não determinística = retrabalho de toda a campanha visual |
| Esforço estimado | M — 2 caminhos (janela + headless) × sequência curta + encode de prova; L se readback forçar software rendering lento |
| Estado no repo hoje | ausente: sem captura, sem vídeo no cliente; agente roda cliente só com `--minimizado` **[EV local]** |

## 1. Objetivo e papel no jogo

Decidir **como nascem os frames** dos vídeos da síntese §9. Arquitetura já travada lá: sequências nascem como câmeras in-engine por evento da sim; vídeo é **produto de captura offline** (dump `Screenshot` → encode FFmpeg), nunca playback dentro do cliente (Bevy 0.20.1 sem loader de vídeo no core — síntese §0.3).

Perguntas do spike, em ordem:

1. `Screenshot` por frame em janela produz sequência íntegra (sem frame duplicado/perdido)?
2. O caminho **headless com render target em imagem** (sem janela) produz a mesma sequência — determinística o bastante para re-simular o mesmo take?
3. Qual o custo (tempo/frame, disco) a 1920×1080@30?

Resposta alimenta: biblioteca-mestra de capturas (5–30 s/ilha/sistema, síntese §9), trailer 60–90 s, export de replay em vídeo (re-sim determinístico + captions do log). Se headless falhar, fallback é captura de janela com câmera roteirizada (síntese §9 **[NV]** até este spike).

## 2. Direção (visual/sonora/de conteúdo)

Spike usa cena mínima procedural existente; direção travada:

- **LOCKS:** masters limpos (1080p horizontal + vertical nativos — síntese §9); nenhum texto queimado no frame de captura (texto/legenda entram no encode, com open captions no Steam **[NV player — síntese §13.9]**); câmera = sistema único de trilhas/gatilhos (220+), aqui só câmera fixa orbital de teste.
- **EXCLUDES:** captura de tela do sistema operacional (jitter de compositor); vídeo gerado por IA nos canônicos (síntese §9); playback embarcado no cliente.
- Cor/espaço: master de captura em PNG; conversão de espaço de cor fica no encode documentado do spike — alvo de render HDR/clipagem **[NV]** até medir.

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | Relatório do spike em `docs/research/` | Veredito janela × headless, contagem de frames, tempos, hashes de amostra |
| 2 | Sequência de prova (fora do pacote) | ≥300 frames PNG 1920×1080 (10 s @30) de cena procedural em movimento |
| 3 | Vídeo de prova encodeado localmente | MP4 H.264 do take de prova (só evidência; codec master final é decisão 220+) |
| 4 | Caderno de bancada (branch temporária) | Modo captura por frame: avança sim por passo fixo, emite `Screenshot`, aguarda conclusão antes do próximo frame |
| 5 | Tabela de custo | ms/frame (captura+readback+disco), GB/take, comportamento com `--minimizado` |

Nada embarca no cliente/pacote (003): frames são produto de distribuição, não asset de runtime.

## 4. Especificações técnicas

| Tema | Fato verificado | Evidência |
|---|---|---|
| Módulo de captura | `bevy_render::view::window::screenshot` existe na **0.20.1** (listado no módulo `window`) | **[EV]** https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/index.html |
| API de captura | Exemplo oficial 0.20.1: `Screenshot::primary_window()` + observer `save_to_disk(path)` | **[EV]** https://docs.rs/crate/bevy/latest/source/examples/window/screenshot.rs (título “bevy 0.20.1”) |
| Assincronia | Captura é assíncrona: entidade com `Screenshot` é despawnada após `ScreenshotCaptured`; quem captura deve observar o evento, não assumir prontidão no mesmo frame | **[EV via docs.rs “latest” retornado em busca 12/12/2026]** — revalidar assinatura exata no pin durante o spike **[NV]** |
| Headless com imagem | Exemplo oficial `externally_driven_headless_renderer` (0.20.1): render target `Image` (500×500 no exemplo), câmera sem janela (`primary_window: None`, `ExitCondition::DontExit`, Winit desabilitado) e `poll(PollType::Wait)` após cada update para drenar readback | **[EV]** https://docs.rs/crate/bevy/latest/source/examples/app/externally_driven_headless_renderer.rs |
| Alternativa pronta | `bevy_dev_tools` 0.20.1 traz `EasyScreenshotPlugin` (tecla, PNG/JPEG/BMP) e, sob feature `screenrecording`, `EasyScreenRecordPlugin` com preset/tune x264 | **[EV via fonte 0.20.1 retornada em busca]** https://docs.rs/crate/bevy_dev_tools/latest/source/src/easy_screenshot.rs — adotar × implementar à mão: decidir no spike **[NV licença/codec embarcado]** |
| Vídeo no core | Sem módulo/loader de vídeo na 0.20.1 pinada; crates de terceiros miram ≤0.19 | síntese §0.3 **[EV síntese]** — reconfirmar por ausência no índice do crate presencialmente **[NV]** |
| Determinismo frame-a-frame | Mesma sequência de inputs ⇒ mesmos PNGs (ou divergência medida) | **[NV]** — é a pergunta central do spike; não afirmar sem os hashes do §8 |

O exemplo headless oficial é a pista de arquitetura: loop externo (`app.update()` manual + `poll(Wait)`) em vez de `app.run()` com janela. O spike testa se esse padrão escala para 1920×1080 encadeado por frame.

## 5. Caminho de produção

1. Bancada com câmera orbital sobre a cena procedural atual (terreno/ilhas do cliente, síntese §0.2).
2. Modo janela primeiro: solicitar `Screenshot` a cada frame, aguardar `ScreenshotCaptured` antes de avançar (serializar o assíncrono).
3. Contar frames pedidos × PNGs gravados; conferir timestamps/numeração sem buracos.
4. Repetir headless no padrão do exemplo oficial (render target `Image`, loop manual, `poll(Wait)`).
5. Repetir o take 2× headless: comparar SHA-256 frame a frame.
6. Encodar prova local com FFmpeg (ferramenta local; licença só importa se embarcar — síntese §9) e inspecionar o MP4.
7. Registrar custo nas duas vias. Greybox = cena procedural; o **método** aprovado aqui é o entregável para 220–239.

## 6. Licença e proveniência (ação obrigatória)

- Frames de cena procedural própria: obra do projeto; masters de captura (220+) entram no manifesto de **distribuição** (não no pacote de módulo), com proveniência “captura in-engine @commit”.
- FFmpeg/x264: uso local de encode não transfere licença ao jogo, **mas** embarcar encoder no produto exigiria auditoria LGPL/GPL — proibido embarcar sem decisão escrita (síntese §9). Plugin `screenrecording` com x264: **[NV]** condições exatas — não adotar sem ficha.
- Hyperframes/Remotion para cards posteriores: fora do escopo deste spike (síntese §9 **[NV]** enquadramento Remotion).

## 7. Acessibilidade e localização

- Captura limpa preserva a opção de open captions (Steam) e `.vtt` pt-BR (síntese §9): master sem texto queimado é requisito do spike, não estética.
- Sequências derivadas (trailer/ver vitória) carregam captions de evento do log da sim (§5.2 da síntese) — o spike só garante que o frame exista para legendá-lo; legenda é 220+.
- Modo reduzir movimento afeta a **câmera de captura** (220+), não este spike — registrar no relatório quais movimentos de câmera o método suporta.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Janela: N frames pedidos ⇒ N PNGs, numeração contígua, zero duplicados (contagem + `sha256sum` amostral).
- [ ] Headless: mesma contagem sem janela aberta; log sem erro de GPU/readback.
- [ ] Determinismo: SHA-256 dos frames do take 1 = take 2 em ≥99% dos frames (divergências listadas com causa, se houver).
- [ ] Custo medido: ms/frame e disco em 1920×1080@30 extrapolados para take de 30 s (tabela no relatório).
- [ ] Encode de prova abre em player comum, sem frame preto inicial/final.
- [ ] Nenhum artefato do spike em `assets/` do pacote; cliente de jogo continua abrindo com `--minimizado` sem regressão.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Fallback |
|---|---|
| Headless lento (readback síncrono por frame) **[NV]** | Captura de janela com Wayland/X11 controlada; ou takes mais curtos por ilha/sistema |
| Assincronia perde frames em rajada **[NV até medir]** | Serialização estrita (esperar `ScreenshotCaptured`) — custo entra na tabela |
| Software rendering em CI sem GPU (**`WGPU_FORCE_FALLBACK_ADAPTER`**) distorce tempo/cor **[NV]** | Medir hardware-alvo real; CI só valida contagem/hash estrutural |
| `screenrecording`/x264 impõe licença de codec **[NV]** | Dump PNG + FFmpeg externo enxuto, nunca encoder embarcado |
| Codec master de arquivamento (síntese §13.9) **[NV]** | Spike fixa só o método de frames; codec é decisão 220+ com fonte primária própria |
