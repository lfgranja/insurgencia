# 234__exportacao-replay-video — Exportação de replay em vídeo (re-sim + legendas do log)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 234__exportacao-replay-video |
| Asset (pt-BR) | Exportador de replay: re-simulação determinística → MP4/WebM com legendas geradas do log de eventos |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P1 |
| Depende de (IDs) | spikes de captura (003–007); sequências 220–228; sistema de replay (207–218 telas) |
| Bloqueia (IDs) | 235 (GIFs de replay), 239 |
| Impacto no jogador | acessibilidade (replay legível sem áudio) + identidade (prova determinística) |
| Esforço estimado | L — pipeline re-sim→captura→legenda automática; depende de spike headless |
| Estado no repo hoje | ausente — sem replay nem vídeo (§§0.2/9 da síntese) |

## 1. Objetivo e papel no jogo

Transformar um replay (comandos + seed) em vídeo publicável: mesma partida,
câmera roteirizada, legendas **geradas do log de eventos da sim** — nunca
transcrição de áudio. Liga com a aposta determinística do núcleo (hash de
estado por tick) e com a accessibilidade sonora (síntese §5.2: todo evento
tem assinatura visual + legenda). Se ausente, replay só é assistível dentro do
cliente e sem legenda reutilizável.

## 2. Direção (visual/sonora/de conteúdo)

Câmera segue o evento narrado pelo log (conversão, sincronia, greve), com
cortes **somente** nos eventos — nada de câmera "cinematográfica" inventada.
Legenda nasce do evento: "[sincronia — 2 participantes]", "[gás lacrimogêneo
— tossindo]", "[a multidão silencia por 2 s]" (modelos da síntese §5.2).
LOCKS: vídeo é **derivação** do replay — mesmo hash de entrada, mesma saída;
sem narração de IA, sem B-roll estranho à partida.
EXCLUDES: gravação de tela manual como "export de replay"; legenda por ASR.

## 3. Entregáveis (lista fechada)

1. `234_exportador_replay_video` (ferramenta/scripts + README de operação locais, fora do pacote do jogo).
2. `234_replay_<id>_1920x1080.mp4` (master por replay exportado).
3. `234_replay_<id>_legenda_pt-BR.vtt` (gerada do log de eventos).
4. `234_replay_<id>_poster_1920x1080.png` (frame limpo).
5. `234_replay_<id>_relatorio.json` (hash de estado inicial/final, ticks, eventos legendados, probe de encode).
6. Linhas de manifesto (síntese §11) por exportação.

## 4. Especificações técnicas

- Saída vídeo: 1920×1080@30 progressivo, H.264 ≥8 Mbps + AAC 48 kHz (YouTube
  1080p SDR [EV: <https://support.google.com/youtube/answer/1722171?hl=en>]);
  WebM VP9 como cópia de docs quando pedida (§235 prefere WebM).
- **Determinismo (local):** re-sim a partir dos comandos/seed do replay deve
  reproduzir o hash de estado registrado no relatório — critério §8, não
  promessa de rede (síntese §0.1: rede/5v5 ainda não existe).
- **Legendas:** `.vtt` closed pt-BR a partir do log (WCAG 2.2 SC 1.2.2 [EV:
  <https://www.w3.org/TR/WCAG22/#captions-prerecorded>]); timestamps em ms do relógio da sim (30 Hz).
- Captura determinística headless = **[NV]** (síntese §§9/13.3) — spike decide.

## 5. Caminho de produção

1. Spike (003–007): provar captura frame-a-frame reproduzível (dump de frames
   ou janela roteirizada) a partir do replay — gate binário antes do exportador.
2. Re-simulador chama o `Mundo` com os comandos do replay; câmera 220–228
   segue eventos do log (não input humano).
3. Mix de áudio diegético in-engine capturado/envio por sistema; **sem música
   externa não licenciada** (síntese §6).
4. Gerador de legendas: mapa evento→frase (§5.2 da síntese) → `.vtt`.
5. Encode local **FFmpeg/LGPL [EV]** (§6) + **Hyperframes Apache-2.0 [EV]**
   só para cards repetidos (título do replay), nunca para o gameplay.
6. Relatório JSON + manifesto; arquivar replay-fonte junto (proveniência).

## 6. Licença e proveniência (ação obrigatória)

- Hyperframes **Apache-2.0 [EV]** (só cards) <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>.
- FFmpeg **LGPL encode local [EV]** <https://ffmpeg.org/legal.html>; não
  embarcar binário no cliente (síntese §9/§11.3: vídeo não embarca).
- Remotion só contraste [EV: <https://www.remotion.dev/license>]; **IA de
  vídeo fora dos canônicos [NV jurídico]** — replay não pode conter cena gerada.
- Proveniência por exportação: replay-fonte (autores dos comandos), hash,
  licenças de SFX/música embutidos — campos da síntese §11 + snapshot datado.

## 7. Acessibilidade e localização

- Legenda do log cobre **som não-fala e fala**: desligar áudio não remove
  informação (GDD §12.4; síntese §5.2).
- Velocidade de replay 0,5×/1×/2× com legenda reajustada proporcionalmente;
  nunca acelerar a janela de sincronia a ponto de ilegibilidade.
- pt-BR master; mapa evento→frase é tabela localizada (EN/FR = novos mapas).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Re-sim reproduz hash final registrado no relatório (teste automatizado).
- [ ] Spike de captura aprovado **ou** fallback de janela documentado (§9).
- [ ] Cada evento sonoro relevante do log vira linha `.vtt` (amostragem: 20
      eventos aleatórios conferidos contra o log).
- [ ] Probe: 1080p30 H.264 ≥8 Mbps + AAC 48 kHz; relatório JSON completo.
- [ ] Poster extraído sem card/legenda queimada.

## 9. Riscos, alternativas e pendências [NV]

- **Bloqueador:** frame-dump determinístico headless [NV] (síntese §13.3);
  fallback captura de janela perde determinismo de câmera — declarar no relatório.
- Replay/rede ainda não existem como produto (síntese §0) — exportador nasce
  sobre replay local de protótipo; migração para replay federado é retrabalho.
- Áudio de replay ao vivo vs. stems §6 (pulso externo [NV/emenda GDD]) — usar
  só camadas já aprovadas.

---
