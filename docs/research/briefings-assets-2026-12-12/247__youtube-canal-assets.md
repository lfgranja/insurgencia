# 247 — YouTube: banner, avatar, thumbnails e capa de Shorts do canal

| Campo | Valor |
|---|---|
| ID / arquivo | 247__youtube-canal-assets |
| Asset (pt-BR) | Banner/avatar do canal, thumbnails e masters verticais de Shorts |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 (condicionado a canal + trailer publicados) |
| Depende de | 002 (logo), 183 (key art), 188 (masters), 220 (capturas/trailer mestre 229–239), 240 (masters) |
| Bloqueia | 244 (embed itch usa este trailer), 254 |
| Impacto no jogador | identidade (vitrine de vídeo; trailer é o embed oficial) |
| Esforço estimado | M — banner com zona segura + thumbs por vídeo + reframe vertical |
| Estado no repo hoje | ausente; canal público = [NV] |

## 1. Objetivo e papel no jogo

Canal oficial: trailer (embed no Steam/itch), devlogs e Shorts de gameplay real.
Banner/avatar dão identidade; thumbnails são a leitura em grade pequena.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** gameplay real de 220 em thumb/Shorts (nada de concept como se fosse jogo);
  logo de 002; texto de thumb curto, vetorial, ≥ legível em miniatura.
- **EXCLUDES:** clickbait com elemento inexistente no jogo; texto gerado por IA;
  rosto de artista vivo/referência; magia/efeito fantástico.

## 3. Entregáveis (lista fechada)

1. `youtube-banner-2560x1440.png` — arte do canal com zona segura central (alvo §10; oficial [NV]).
2. `youtube-avatar-800x800.png` — foto do canal (alvo do projeto; oficial [NV]).
3. `youtube-thumbs/thumb-trailer/master.png` + export final — thumbnail do trailer mestre.
4. `shorts/short-01..03-2160x3840.png` — posters verticais de Shorts (alvo §10) a partir de clipes 229–239.
5. `youtube-trailer-master.mp4` + `.vtt` pt-BR — mestre do trailer (detalhe em 229–239; aqui só o registro de publicação/embed).

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Banner | alvo do projeto 2560×1440 com zona segura 1235×338 (§10) | [NV] doc oficial não acessível na verificação (página answer retornou 404) — **revalidar no painel/YouTube Studio** |
| Thumbnail | alvo §10: master até 3840×2160; export final a confirmar | [NV] revalidar no painel |
| Shorts verticais | alvo 2160×3840 (master de reframe) | [NV] revalidar no painel |
| Trailer | 1920×1080@30, H.264 ≥8 Mbps + AAC 48 kHz; open captions no Steam, `.vtt` no YouTube (§9 da síntese) | projeto (220–239) |

Referência oficial a revalidar: https://support.google.com/youtube/ (ajuda do canal).
Não copiar dimensão de blog como fato.

## 5. Caminho de produção

1. Banner: composição Krita de 183+002 com marcação da zona segura no template do painel.
2. Avatar: símbolo de 240 em quadrado (teste circular + 32 px).
3. Thumbs: frame in-engine de 220 + texto vetorial (Inkscape) — nunca IA.
4. Shorts: reframe programático (Hyperframes/FFmpeg) do trailer/clipes de 229–239, poster = frame com logo de 002.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; trilha/vozes só de fontes do §5–6 da síntese
(licenças por faixa). Snapshot datado da ajuda oficial na data de publicação.

## 7. Acessibilidade e localização

- `.vtt` pt-BR com sons não-fala (`[alavanca — 1 de 3]`, `[gás lacrimogêneo — tossindo]`; síntese §5.2/§9) + open captions quando o player não tiver CC.
- Thumb não é única portadora de informação (título do vídeo carrega o texto).
- Shorts legíveis sem som (legendas queimadas no reframe, salvo regra do painel em contrário [NV]).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Banner confere no preview do canal (desktop/TV/mobile) sem cortar logo/grupo.
- [ ] Thumb legível a ~120 px de largura; trailer com `.vtt` pt-BR sincronizado.
- [ ] Shorts verticais sem letterbox errado; poster é frame real.
- [ ] Embed (YouTube) toca no Steam/itch de teste antes da publicação.

## 9. Riscos, alternativas e pendências [NV]

- Dimensões/limites oficiais atuais: [NV] — página de ajuda retornou 404 na verificação de 12/12/2026; **não canonizar os alvos §10 sem painel**.
- Content-ID em Shorts ≤60 s (síntese §9): trilha só de fontes licenciadas p/ plataforma.
- Sem canal/trailer: briefing pronto, canal não abre.
