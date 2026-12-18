# 230__teasers-15s-vertical-horizontal — Teasers de 15 s (vertical e horizontal)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 230__teasers-15s-vertical-horizontal |
| Asset (pt-BR) | Teasers curtos 15 s em 9:16 e 16:9 derivados do trailer principal |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P1 |
| Depende de (IDs) | 229 (master), 237 (end slate compacto), 220–228 |
| Bloqueia (IDs) | 239 |
| Impacto no jogador | identidade (descoberta fora da Steam: feeds verticais) |
| Esforço estimado | M — 2 reframing roteirizados a partir do master, sem recaptura |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Versões de 15 s para feeds e embeds: converter em **um** loop completo —
hook de grupo → ação coletiva → payoff de Autogestão → end slate — sem
explicar o jogo inteiro (isso é o §229). Sistema ligado: sincronia 3/3 +
conversão (GDD §8.3/§9–§10 via síntese §9). Se ausente, sobra só o trailer
longo, que não cabe em narração de feed nem em anúncio curto.

## 2. Direção (visual/sonora/de conteúdo)

- **Horizontal (1920×1080):** 0–3 s hook sincronia; 3–9 s propaganda+greve em
  cortes de 2 s; 9–13 s Autogestão (pulso Ilha Central); 13–15 s end slate §237.
- **Vertical (1080×1920):** recorte **roteirizado**, não centro-crop cego —
  ação mantida na faixa central segura; HUD essencial duplicado por card
  Hyperframes quando o HUD 16:9 sair do quadro. 0–3 s hook; 3–10 s coleta→
  propaganda; 10–13 s sincronia 3/3; 13–15 s end slate vertical §237.
LOCKS: grupo ≥2, mesmo payoff, cards pt-BR queimados idênticos nas 2 versões.
EXCLUDES: IA de vídeo, texto gerado, barras/padding queimados no arquivo
(YouTube pede para **não** adicionar padding/barras pretas diretamente ao
vídeo vertical/quadrado [EV: <https://support.google.com/youtube/answer/6375112?hl=en>]).

## 3. Entregáveis (lista fechada)

1. `230_teaser15_horizontal_1920x1080.mp4` (16:9, pt-BR queimado).
2. `230_teaser15_vertical_1080x1920.mp4` (9:16, pt-BR queimado).
3. `230_teaser15_horizontal_legenda_pt-BR.vtt`.
4. `230_teaser15_vertical_legenda_pt-BR.vtt`.
5. `230_teaser15_poster_H_1920x1080.png` e `230_teaser15_poster_V_1080x1920.png` (frames limpos, sem texto — via §236).
6. Linhas de manifesto dos 6 arquivos (síntese §11).

## 4. Especificações técnicas

- **YouTube Shorts [EV]:** vídeos curtos verticais/quadrados de **até 3 min**
  são Shorts; upload aceita arquivo curto quadrado/vertical de até 3 min
  <https://support.google.com/youtube/answer/15424877?hl=en> ·
  <https://support.google.com/youtube/answer/12779649?hl=en>. Regra prática
  deste ID: 15 s ≪ 60 s — evita o bloqueio global que atinge Shorts >1 min
  com claim de copyright ativo [EV, mesma URL 15424877; síntese §9: "≤60 s
  evita bloqueio Content-ID em Shorts"]. Música: usar só faixas licenciadas no
  manifesto (§6) — claim muda a distribuição, não a arte.
- **Meta Reels via API [EV]:** 9:16, 1080×1920 recomendado (mín. 540×960),
  24–60 fps, duração 3–90 s na API, MP4/H.264, AAC-LC 48 kHz estéreo
  <https://developers.facebook.com/docs/video-api/guides/reels-publishing/>.
  **Duração e limites orgânicos no app = [NV]** (distinguir API de orgânico).
- **TikTok:** página de specs de anúncios consultada retornou "o artigo não
  existe mais/falhou ao carregar" em 12/12/2026 [EV da ausência:
  <https://ads.tiktok.com/help/article/video-specifications-and-requirements?lang=en>];
  página de suporte orgânico é JS sem texto extraível — **specs e duração
  orgânica TikTok = [NV]**, revalidar na tela de upload no dia.
- Encode dos dois masters: 1920×1080@30 e 1080×1920@30, H.264 ≥8 Mbps
  (YouTube 1080p SDR a fps padrão [EV:
  <https://support.google.com/youtube/answer/1722171?hl=en>]), AAC 48 kHz.

## 5. Caminho de produção

1. Cortar do master §229 (não recapturar): selecionar cenas da §2.
2. Reframe vertical em **Hyperframes (Apache-2.0 [EV]** — §6): peça 1080×1920
   com safe-area central; cards queimados idênticos ao horizontal.
3. Exportar `.vtt` pt-BR (closed, YouTube/site) além das queimadas.
4. Encode local **FFmpeg/LGPL** (§6); probe arquivado.
5. QC §8 (incl. teste em celular real/emulador com chrome da plataforma).

## 6. Licença e proveniência (ação obrigatória)

- Hyperframes **Apache-2.0 [EV]** <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>;
  render local sem conta/telemetria de conteúdo [EV: <https://hyperframes.heygen.com/faq>].
- FFmpeg **LGPL encode local [EV]** <https://ffmpeg.org/legal.html> — sem
  embarcar binário no cliente; auditoria só se embarcar (síntese §9).
- Remotion só contraste [EV: <https://www.remotion.dev/license>] — não adotado.
- IA de vídeo **fora dos canônicos [NV jurídico]** (termos divergentes).
- Áudio/música reaproveitados do §229 com as mesmas linhas de manifesto
  (síntese §11); nenhum stem novo sem licença arquivada.

## 7. Acessibilidade e localização

- Feed roda mudo por padrão: queimadas pt-BR obrigatórias (síntese §9 mudo-legível).
- `.vtt` pt-BR closed para YouTube/site; sons não-fala entre colchetes
  (ex.: "[cliques — 1, 2, 3]", "[gás — tossindo]").
- Vertical: legenda fora das zonas de UI da plataforma **[NV — layout muda]**;
  manter texto na faixa central e longe das bordas.
- Cor nunca sozinha: sincronia lê-se por "3/3" + forma (GDD §12.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 15,0 s ±0,5 s nos dois arquivos; estrutura 0–3/3–10/10–13/13–15 conferida.
- [ ] Vertical 1080×1920 sem barras pretas queimadas [EV YouTube acima]; ação
      legível com chrome de Shorts/Reels por cima (teste visual em aparelho).
- [ ] H.264 ≥8 Mbps + AAC 48 kHz stereo (`ffprobe` no manifesto).
- [ ] Hook vende sem som nos 3 primeiros segundos (teste mudo a 1×).
- [ ] `.vtt` pt-BR válido e sincronizado nos dois cortes.

## 9. Riscos, alternativas e pendências [NV]

- **Duração orgânica Reels/TikTok = [NV]**; specs TikTok Ads = [NV] (página
  primária morta, §4). Não prometer duração além do verificado (Shorts 3 min
  [EV] e Reels API 3–90 s [EV] são tetos de plataforma, não de formato).
- Safe-areas de feed mudam sem aviso: manter margem conservadora [NV].
- Claim de áudio em Short >1 min bloqueia globalmente [EV] — 15 s não elimina
  claim, só o bloqueio por duração; manter trilha licenciada.

---
