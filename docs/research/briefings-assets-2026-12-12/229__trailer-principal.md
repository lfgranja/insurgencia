# 229__trailer-principal — Trailer principal (60–90 s)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 229__trailer-principal |
| Asset (pt-BR) | Trailer principal do Insurgência (master 16:9 com versões Steam/YouTube) |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P0 |
| Depende de (IDs) | 220–228 (sequências in-engine); marca/logo 001–002; áudio/música 140–166; capturas P0 (§§1–4 da síntese) |
| Bloqueia (IDs) | 230, 231, 235, 236, 237, 239 |
| Impacto no jogador | identidade + legibilidade de gameplay (primeira impressão na loja) |
| Esforço estimado | L — captura limpa reutilizável de §§1–4 + 12 cenas roteirizadas + QC segundo a segundo |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese); cliente 100% procedural |

## 1. Objetivo e papel no jogo

É o primeiro vídeo da página da loja e o master de onde derivam teasers,
microtrailer, GIFs e poster. Deve comunicar, **sem som e em <10 s**, o loop
canônico: coletar → construir/propagar → sincronizar → greve → **Autogestão na
Ilha Central** (vitória nunca é destruir base inimiga — síntese §9; GDD §§5–6).
Grupos de ≥2 em toda tomada coletiva (GDD §13.5); nenhum herói solitário,
nenhuma magia. Se ausente, a loja mostra só screenshots e o microtrailer (§231)
não tem segundos vendáveis para costurar.

## 2. Direção (visual/sonora/de conteúdo)

Gameplay real de 16:9 com HUD visível (Steam recomenda gameplay primeiro e HUD
na tela — §4). Paleta por rota do GDD §13.3 (Floresta verde-água/terracota;
Cidade cinza/ocre; Industrial ferrugem/grafite; Delta verde-pântano/azul) e
Ilha Central gesso neutro [HIPÓTESE do GDD]. Som **diegético** (GDD §13.4:
máquinas, papel, tosse, cliques — sem orquestra épica); a conversão por
Propaganda é recompensa pelo **silêncio de 2 s** (síntese §5.2).
LOCKS: grupo ≥2; sem aura/brilho de escolhido; sem texto gerado por IA;
identidade das 6 funções e da sequência sincronia (3 aliados/5 s — GDD §8.3).
EXCLUDES: IA de vídeo nos canônicos, marcas reais, estereótipos, montagem que
finja multiplayer/rede inexistente (síntese §0: sem networking real ainda —
rotular captura de bot/protótipo como tal no manifesto, nunca como partida 5v5).

**Estrutura por cenas (82 s, dentro dos 60–90 s da síntese §9):**

| Tempo | Cena | Função / legenda queimada (Steam) |
|---|---|---|
| 0:00–0:05 | **Hook** — sincronia 3/3 em plano legível (grupo ≥2, contador "3/3") | prova o pilar em 5 s; sem logo |
| 0:05–0:12 | Premissa — pullback 3 rotas → Ilha Central | card: "5v5 · vença pela Autogestão na Ilha Central" (1 frase) |
| 0:12–0:20 | Coletar — Camponês no ponto de coleta, painel +Materiais/+Suprimentos | "[coleta — materiais]" |
| 0:20–0:29 | Propaganda — panfletos, Súdito para e troca de faixa; silêncio 2 s | "[a multidão silencia]" |
| 0:29–0:38 | Sincronia dupla leitura — sucesso 3/3; corte 3 s de falha escalonada (gás baixo, tosse, expulsão) | "[sincronia — 3 participantes]" / "[gás lacrimogêneo — tossindo]" |
| 0:38–0:47 | Greve — Artesão sabota + Guerreiro ergue barricada + Intelectual negocia (mesmo intervalo) | "[máquinas param]" |
| 0:47–0:55 | Construção — barricada e Ponte Provisória Delta por terços | "[construção — ponte]" |
| 0:55–1:02 | Montagem ritmo — alavancas 1-2-3, escudo físico, impacto corpo-a-corpo | "[alavanca — 1 de 3]" |
| 1:02–1:12 | Autogestão — pulso/sino+bandeiras+papéis no mesmo tick (síntese §4) | sem card; deixar ler |
| 1:12–1:17 | Arquipélago — 3 rotas→centro, nós acendem por forma | — |
| 1:17–1:22 | **End slate** (§237) — logo + INSURGÊNCIA | hold legível ≥2 s no fim |

## 3. Entregáveis (lista fechada)

1. `229_trailer_principal_master_1920x1080.mp4` — arquivo-mestre de arquivamento (codec final [NV], §9).
2. `229_trailer_steam_EN_1920x1080.mp4` — versão Steam base (inglês), **open captions queimadas**.
3. `229_trailer_steam_PT-BR_1920x1080.mp4` — variante de idioma pt-BR (Steam Advanced Settings).
4. `229_trailer_steam_FR_1920x1080.mp4` — variante de idioma fr.
5. `229_trailer_youtube_1920x1080.mp4` — mesmo corte, **sem** queimar legenda de fala (só cards de premissa).
6. `229_legenda_pt-BR.vtt`, `229_legenda_en.vtt`, `229_legenda_fr.vtt` — closed captions acessíveis (YouTube/site), com sons não-fala.
7. `229_poster_frame_1920x1080.png/.jpg` — frame extraído **antes** dos cards (origem do §236).
8. `229_contact-sheet_1fps.png` + `229_qc-segundos-vendaveis.md` — folha 1 frame/s e mapa dos 6 s do microtrailer (§231).
9. `229_mix-stems.wav` (master fora do pacote) + relatório de loudness (§8).
10. Linhas de manifesto (§11 da síntese) para cada arquivo acima.

## 4. Especificações técnicas

- **Steam [EV]:** até 1920×1080, 30/29,97 ou 60/59,94 fps, bitrate alto
  (5.000+ Kbps), `.mov/.wmv/.mp4`, H.264 + AAC preferidos, 16:9 preferido,
  áudio rebaixado para estéreo regular na transcodificação — mesma exigência
  nas 3 variantes consultadas (EN/PT/FR):
  <https://partner.steamgames.com/doc/store/trailer> ·
  <https://partner.steamgames.com/doc/store/trailer?l=portuguese> ·
  <https://partner.steamgames.com/doc/store/trailer?l=french>
- **Master deste ID (proposta travada):** 1920×1080, **30 fps progressivo**,
  H.264 High Profile, **≥8 Mbps** vídeo (síntese §9; YouTube recomenda 8 Mbps
  para 1080p SDR a 24/25/30 fps [EV]
  <https://support.google.com/youtube/answer/1722171?hl=en> — pt-BR/fr idem com
  `?hl=pt-BR` / `?hl=fr`), AAC-LC **48 kHz** estéreo, BT.709 SDR [EV, mesma URL].
  1920×1080 é a resolução comum que a Steam indica para evitar falha de
  processamento; áudio em 44 ou 48 kHz [EV, URL Steam acima].
- **Idiomas no Steam [EV]:** com trailers multilíngues, o vídeo base deve ser
  o inglês; variantes por idioma da conta do cliente (URL Steam acima).
- **Legendas:** Steam = **open captions queimadas** (decisão da síntese §9:
  "Steam = open captions queimadas (mudo-legível)"); YouTube/site = closed
  `.vtt` WCAG 2.2 SC 1.2.2 [EV] <https://www.w3.org/TR/WCAG22/#captions-prerecorded>
  (síntese §9: "é o piso de legendas (incl. sons não-fala)").
- **Sem playback embarcado:** vídeo não entra no cliente (síntese §9/§11.3).

## 5. Caminho de produção

1. Capturar limpo in-engine por cena (biblioteca-mestra 1080p da síntese §9,
   5–30 s/ilha/sistema; sequências 220–228). Não usar IA de vídeo.
2. Compor cards/overlays/legendas queimadas em **Hyperframes** (HTML/CSS/JS,
   render determinístico local — repositório
   <https://github.com/heygen-com/hyperframes> [EV]); preview/render locais com
   `hyperframes doctor/lint/check` [EV: <https://hyperframes.heygen.com/faq>].
3. Codificar com **FFmpeg local** (LGPL — §6): H.264 ≥8 Mbps + AAC 48 kHz.
4. Gerar `.vtt` a partir do roteiro de legendas da §2 (mesma fonte das queimadas).
5. QC (§8) → manifesto (§6) → upload Steam (base EN + variantes) e YouTube.
Greybox provisório: captura procedural atual do cliente, só para aprovar ritmo
de corte; final exige §§1–4 com visual real (bloqueador conhecido, §9).

## 6. Licença e proveniência (ação obrigatória)

- **Hyperframes: Apache-2.0 [EV]** — texto em
  <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>; FAQ: framework,
  CLI e skills são Apache-2.0, render local grátis e sem conta; mídia adicionada
  mantém a própria licença [EV: <https://hyperframes.heygen.com/faq>].
- **FFmpeg: LGPLv2.1 ou posterior [EV]** para o núcleo; partes opcionais sob GPL
  se habilitadas — encode **local, sem embarcar binário** no jogo
  <https://ffmpeg.org/legal.html>. Se um dia embarcar, auditoria própria
  (síntese §9) + [NV jurídico] de patentes H.264 (a própria página legal avisa
  que não é aconselhamento jurídico [EV, mesma URL]).
- **Remotion: só contraste, não adotado [EV]** — licença Company requerida fora
  das elegibilidades Free (indivíduo/até 3 pessoas/sem fins lucrativos
  qualificado); preços consultados em 12/12/2026 (Automators US$ 0,01/render,
  mínimo US$ 100/mês; Creators US$ 25/mês/assento) em
  <https://www.remotion.dev/license> e FAQ
  <https://www.remotion.dev/docs/license/faq>. Síntese §9: só com enquadramento
  escrito [NV].
- **IA de vídeo (Veo/Runway/Kling/Seedance etc.): FORA dos canônicos** —
  termos divergentes **[NV jurídico]** (não verificados termo a termo aqui).
- Música/SFX embutidos: só linhas aprovadas no manifesto (§11 da síntese:
  `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao,
  sha256, bytes, restricoes, tecnico{…}, verificacao{…}`); snapshot datado da
  licença em `LICENSES/` antes de copiar qualquer arquivo. Pulso percussivo
  externo (stems B, síntese §6) exige emenda ao GDD §13.4 — até lá, trilha só
  diegética/ambiente.

## 7. Acessibilidade e localização

- **Mudo-legível (QC, não gosto):** hook, premissa, sincronia e payoff se
  entendem com volume 0 — a Steam avisa que o cliente pode ter <10 s e ver sem
  som [EV, URLs Steam EN/PT/FR da §4].
- Legendas pt-BR com **[sons não-fala entre colchetes]** (modelos da síntese
  §5.2); ≤2 linhas, emissor identificado quando houver voz.
- Daltonismo: nenhuma informação só por cor — sincronia por número+forma
  (GDD §12.4); cartões de premissa sem depender de vermelho/verde.
- Localização: PT-BR é master de autoria; EN/FR via Advanced Settings da Steam
  (base = EN [EV]); termos estrangeiros glossados na 1ª ocorrência no material.
- Escala: cards com contraste ≥4,5:1 (texto) — piso GDD §12.4/WCAG AA.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Duração 60–90 s; estrutura da §2 conferida timecode a timecode.
- [ ] 1920×1080, 30 fps progressivo, H.264 ≥8 Mbps, AAC 48 kHz estéreo
      (probe com `ffprobe` arquivado no manifesto).
- [ ] **Teste mudo:** revisor sem áudio resume premissa+loop em ≤10 s.
- [ ] **Cada 1 s vendável:** contact-sheet 1 fps — nenhum segundo é frame
      morto/transição vazia; 6 segundos distintos nomeados para o §231.
- [ ] Poster (§236) sai de frame **sem texto** do master pré-cards.
- [ ] `.vtt` pt-BR sincronizado (amostra 0:29–0:38 falha+sucesso conferida).
- [ ] Loudness medido (`loudnorm`/`ebur128`, true-peak ≤ −1 dBTP — síntese
      §11.2); alvo de plataforma = [NV] até medir no upload (§9).
- [ ] Nenhum quadro com gameplay fingindo rede/5v5 real sem rótulo no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- Captura determinística headless para vídeo = **[NV]** (síntese §§9/13.3);
  fallback: captura de janela com câmera roteirizada.
- Codec de arquivamento do master = [NV] (síntese §13.9); suporte a closed
  captions no player Steam = [NV] — presumir que **não há**, daí open captions.
- Upload Steam não pode lançar enquanto codifica; fila FIFO pode levar horas
  [EV, URL Steam] — agendar margem, nunca no dia do lançamento.
- Se §§1–4 de visual estiverem greybox, trailer final fica bloqueado: publicar
  só "protótipo" rotulado ou adiar (§5).

---
