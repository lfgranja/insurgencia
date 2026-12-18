# 239__kit-imprensa-video — Kit de imprensa: seção de vídeo

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 239__kit-imprensa-video |
| Asset (pt-BR) | Pacote de vídeo para imprensa/criadores: masters, B-roll limpo, legendas e ficha de licenças |
| Categoria | distribuição |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P1 |
| Depende de (IDs) | 229, 230, 232, 234, 236, 237; kit de loja/imprensa 240–254 (template `presskit.html` MIT, síntese §10) |
| Bloqueia (IDs) | — (entrega final de distribuição) |
| Impacto no jogador | identidade (cobertura fiel ao jogo real) |
| Esforço estimado | M — curadoria + hashes; nenhum arquivo novo de captura |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Dar a jornalistas/criadores tudo para publicar sobre o Insurgência **sem
inventar** nada: trailer aprovado, B-roll limpo por sistema, legendas, poster
e a ficha exata do que cada arquivo é (gameplay real? protótipo sem rede?
greybox?). Liga com a regra de cápsulas/screenshots reais da Steam (síntese
§10) e com a honestidade de escopo (sem 5v5/rede ainda — síntese §0).

## 2. Direção (visual/sonora/de conteúdo)

Curadoria, não criação: só entram arquivos aprovados por 229–237 com QC verde.
B-roll **limpo** = sem cards de premissa/legendas queimadas (a imprensa legenda
como quiser; `.vtt` acompanha). Nada de IA de vídeo apresentado como gameplay.
LOCKS: nomes de arquivo com sistema+duração; ficha de licenças por arquivo.
EXCLUDES: cena greybox sem rótulo, música sem licença arquivada, "gameplay
5v5" encenado.

## 3. Entregáveis (lista fechada)

Estrutura `239_kit-imprensa-video/` (zip gerado na distribuição, fora deste briefing):
1. `01_trailer/` — §229 YouTube 1920×1080 + `.vtt` pt-BR/en/fr + poster §236.
2. `02_teasers/` — §230 horizontal+vertical (mp4 + vtt).
3. `03_broll-limpo/` — 6 clips §232 **sem cards** (20–45 s, 1080p30) + poster por clip.
4. `04_loops-docs/` — §235 WebM (opcionais p/ embeds leves).
5. `05_end-slate/` — §237 mp4 + frames finais.
6. `06_ficha.md` — fact sheet de vídeo: duração/codec/legendas por arquivo.
7. `07_creditos-licencas.md` — por arquivo: fonte, licença, crédito devido (síntese §11).
8. `08_manifest.json` — hashes/bytes de todos os itens (verificação do receptor).

## 4. Especificações técnicas

- Masters como aprovados em 229/230/232: 1080p30 (vertical 1080×1920 no
  teaser), H.264 ≥8 Mbps + AAC 48 kHz [EV: YouTube
  <https://support.google.com/youtube/answer/1722171?hl=en>; Steam
  <https://partner.steamgames.com/doc/store/trailer>], BT.709.
- Formatos de plataforma já verificados nos IDs de origem: Shorts ≤3 min
  [EV: <https://support.google.com/youtube/answer/12779649?hl=en>], Reels API
  9:16 3–90 s [EV: <https://developers.facebook.com/docs/video-api/guides/reels-publishing/>];
  **orgânico Reels/TikTok e specs TikTok Ads = [NV]** — a ficha (§3 item 6)
  repete os [NV], nunca os converte em promessa.
- Embeds: versão YouTube com closed `.vtt` (não a Steam queimada) é a cópia de
  imprensa; Steam open captions ficam só na loja (§229/§7).

## 5. Caminho de produção

1. Coletar cópias aprovadas de 229/230/232/235/236/237 (nunca regenerar encode).
2. Exportar B-roll limpo a partir das capturas mestras (antes dos cards).
3. Montar ficha + créditos a partir do manifesto (síntese §11) — fonte única.
4. Gerar `08_manifest.json` (SHA-256/bytes) e conferir extração do zip.
5. Publicar dentro do kit 240–254 (`presskit.html` MIT — síntese §10) com os
   [NV] explicitados na ficha.

## 6. Licença e proveniência (ação obrigatória)

- Cada arquivo carrega sua licença no `07_creditos-licencas.md` (snapshot
  datado em `LICENSES/`, síntese §11); tools: Hyperframes **Apache-2.0 [EV]**
  <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>, FFmpeg
  **LGPL local [EV]** <https://ffmpeg.org/legal.html> (encodes já aprovados).
- Remotion só contraste [EV: <https://www.remotion.dev/license>]; **IA de
  vídeo fora dos canônicos [NV jurídico]** — nenhum item do kit é gerado por IA.
- Rejeitar no kit qualquer item CC BY-SA/-NC/-ND ou sem cessão (síntese §0.4);
  em dúvida, cortar o item e registrar o corte na ficha.

## 7. Acessibilidade e localização

- Todo item com fala/ação sonora acompanha `.vtt` pt-BR (closed) — WCAG 2.2
  SC 1.2.2 [EV: <https://www.w3.org/TR/WCAG22/#captions-prerecorded>].
- B-roll limpo permite legenda própria do veículo sem dupla legenda queimada.
- Ficha em pt-BR com EN/FR dos nomes de arquivo; créditos legíveis em texto.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Zip extrai limpo; `08_manifest.json` confere hash/bytes de 100% dos itens.
- [ ] Nenhum item sem linha em `07_creditos-licencas.md`; nenhum greybox sem rótulo.
- [ ] Ficha lista [NV] de plataforma exatamente como nos IDs de origem.
- [ ] B-roll sem cards conferido frame a frame (amostra início/meio/fim).

## 9. Riscos, alternativas e pendências [NV]

- Kit envelhece rápido: cada novo trailer exige novo kit (versionar pasta por
  data/build no nome do zip).
- Dependência do template 240–254 para a página; sem ele, entregar só a pasta
  de arquivos (este ID) sem a página.
- Direitos de música/SFX embutidos dependem das linhas 140–166 — item sem
  licença arquivada **não entra**, mesmo que o vídeo esteja bonito.

---
