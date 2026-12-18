# 231__cortes-6s-30s-microtrailer — Cortes 6 s/30 s e o microtrailer da Steam

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 231__cortes-6s-30s-microtrailer |
| Asset (pt-BR) | Corte manual de 6 s (loop), corte de 30 s e mapa de segundos do microtrailer Steam |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P1 (mapa de segundos) / P2 (cortes manuais pagos) |
| Depende de (IDs) | 229 (master + contact-sheet), 237 |
| Bloqueia (IDs) | 239 |
| Impacto no jogador | identidade (6 s de vitrine na loja) + acessibilidade (loop mudo-legível) |
| Esforço estimado | S — edição a partir do master §229 já aprovado com QC 1 fps |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Três coisas distintas que não se confundem: **(a)** o microtrailer que a Steam
gera sozinha a partir do §229; **(b)** um corte manual de 6 s em loop para
anúncio/social; **(c)** um corte de 30 s (trailer curto para usos que não
aceitam 82 s). Sistemas mostrados: sincronia (GDD §8.3), propaganda, greve —
os três beats que um estranho entende em 1 s cada. Se o mapa de segundos (a)
falhar, a vitrine da loja mostra 6 segundos mortos escolhidos pela Valve.

## 2. Direção (visual/sonora/de conteúdo)

- **Mapa (a):** 6 segundos nomeados no §229, um por função narrativa —
  hook sincronia, coleta, propaganda, greve, construção, autogestão. Cada um
  deve funcionar **congelado em 1 frame** (microtrailer é mudo e pequeno).
- **Loop 6 s (b):** 0–2 s grupo sinaliza; 2–4 s 3/3 confirma; 4–6 s pulso de
  conversão devolve ao frame inicial (loop sem corte seco visível).
- **Corte 30 s (c):** 0–5 hook; 5–10 premissa (1 card); 10–20 coletar+
  propaganda; 20–26 sincronia+greve; 26–28 autogestão; 28–30 end slate §237.
LOCKS: mesmos locks do §229 (grupo ≥2, sem magia, sem IA de vídeo).
EXCLUDES: prometer controle sobre o microtrailer gerado (impossível, §4).

## 3. Entregáveis (lista fechada)

1. `231_mapa-microtrailer-segundos.md` — 6 timecodes do §229 (início/fim/frame-prova de cada 1 s).
2. `231_loop6s_1080x1920.mp4` — loop vertical 6 s (social/anúncio).
3. `231_loop6s_1920x1080.mp4` — loop horizontal 6 s.
4. `231_corte30s_1920x1080.mp4` — trailer curto 30 s.
5. `231_corte30s_legenda_pt-BR.vtt` (loop 6 s: legenda queimada apenas, sem `.vtt`).
6. Linhas de manifesto (síntese §11) dos arquivos 2–4.

## 4. Especificações técnicas

- **Microtrailer Steam [EV, EN/PT/FR]:** vídeo de **6 s em loop** para
  locais de quick-view da loja; a Steam o gera a partir do **primeiro vídeo**
  da página, extraindo **seis clipes de 1 s** de vários pontos e costurando-os;
  **não é possível customizar** — <https://partner.steamgames.com/doc/store/trailer> ·
  <https://partner.steamgames.com/doc/store/trailer?l=portuguese> ·
  <https://partner.steamgames.com/doc/store/trailer?l=french>.
  Consequência: o "entregável Steam" deste ID é o **mapa de segundos** (item 1
  da §3) + o §229 desenhado para eles, nunca um arquivo de microtrailer.
- **Corte 30 s / loops:** mesmos encodes do §229 (1080p30 H.264 ≥8 Mbps +
  AAC 48 kHz; YouTube 1080p SDR 8 Mbps [EV:
  <https://support.google.com/youtube/answer/1722171?hl=en>]; Steam 5.000+
  Kbps [EV, URLs acima]).
- **Shorts [EV]:** até 3 min, quadrado/vertical
  <https://support.google.com/youtube/answer/12779649?hl=en>; ≤60 s evita o
  bloqueio de Short >1 min com claim ativo [EV:
  <https://support.google.com/youtube/answer/15424877?hl=en>].
- **Reels API [EV]:** 9:16 1080×1920 (mín. 540×960), 24–60 fps, 3–90 s
  <https://developers.facebook.com/docs/video-api/guides/reels-publishing/>;
  **duração orgânica = [NV]**.
- **TikTok Ads/orgânico = [NV]** — página primária de specs retornou artigo
  inexistente em 12/12/2026 [EV: <https://ads.tiktok.com/help/article/video-specifications-and-requirements?lang=en>];
  revalidar no Ads Manager antes de qualquer uso pago.

## 5. Caminho de produção

1. A partir do contact-sheet 1 fps do §229, nomear os 6 segundos (frame-prova
   anexado a cada um) e travar o mapa (item 1).
2. Montar loop 6 s e corte 30 s no master; cards/loop-point em **Hyperframes
   Apache-2.0 [EV]** (§6).
3. Encode local **FFmpeg/LGPL [EV]** (§6); conferir loop sem salto no último frame.
4. Conferir na loja (preview Steam) se o microtrailer gerado costurou segundos
   legíveis; se não, ajustar o §229 (não existe upload de microtrailer).

## 6. Licença e proveniência (ação obrigatória)

- Hyperframes **Apache-2.0 [EV]** <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>;
  FAQ (render local grátis, mídia mantém licença própria) [EV:
  <https://hyperframes.heygen.com/faq>].
- FFmpeg **LGPLv2.1+**, encode local sem embarcar binário [EV:
  <https://ffmpeg.org/legal.html>]; patentes H.264/distribuição = [NV jurídico].
- Remotion só contraste [EV: <https://www.remotion.dev/license>]; IA de vídeo
  fora dos canônicos **[NV jurídico]**.
- Reaproveita áudio/licenças do §229 via manifesto (síntese §11) — nenhuma
  licença nova neste ID; snapshot datado arquivado na primeira cópia.

## 7. Acessibilidade e localização

- Loop 6 s é mudo por natureza: ação + contador "3/3" leem-se sem legenda;
  card queimado único opcional ("sincronia — 3 de 3") sem cobrir a ação.
- Corte 30 s: queimadas Steam + `.vtt` pt-BR closed (YouTube/site), como §229.
- Nenhum flash/estroboscópio no loop (limiar WCAG = [NV], síntese §13.9 —
  manter transições suaves §238 e testar antes de loopar).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Mapa com 6 timecodes + frame-prova; cada segundo aprovado congelado e mudo.
- [ ] Loop 6 s: último frame casa com o primeiro (diferença visual imperceptível).
- [ ] Corte 30 s: estrutura 0–5/5–10/10–20/20–26/26–28/28–30 conferida.
- [ ] Probe: H.264 ≥8 Mbps, AAC 48 kHz, durações nominais ±0,5 s.
- [ ] Preview real do microtrailer gerado na página conferido pós-encode Steam.

## 9. Riscos, alternativas e pendências [NV]

- **Risco central:** a Steam escolhe os 6×1 s — se o §229 tiver segundos
  mortos, o microtrailer nasce morto e **não há override [EV]**; mitigação é
  o mapa/QC 1 fps do §229, não um upload novo.
- Duração orgânica Reels/TikTok e specs TikTok Ads = **[NV]** (§4).
- Se o loop 6 s for usado em anúncio pago, revalidar specs no painel da
  plataforma no dia (nunca de memória/blog).

---
