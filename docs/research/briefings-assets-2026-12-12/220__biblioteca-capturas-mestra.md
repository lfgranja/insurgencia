# 220 — Biblioteca-mestra de capturas (Insurgência, 2026-12-12)

> Premissa verificada (vale para 220–239): Bevy 0.20.1 **sem playback de vídeo** —
> na lista de módulos/features consultada não há módulo/loader de vídeo; a feature
> `mp4` consta como *formato de áudio AAC via symphonia*, não como vídeo **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> Logo toda “sequência” deste bloco é **câmera/trilha in-engine disparada por evento
> da sim**, num sistema só, pulável, com modo reduzir-movimento; exportação externa
> (trailer/teaser/GIF) **deriva de captura offline**, nunca de arquivo embarcado.
> `bevy_cutscene 0.1.0` existe (Apache-2.0) mas exige `bevy ^0.19` + `ffmpeg-next
> ^8.1.0` **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0 ·
> https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — compatível com
> o pin `=0.20.1` = **[NV]** (port/auditoria FFmpeg-patentes, síntese §13.3).
> Base: template `_TEMPLATE-briefing.md`, síntese `2026-12-12-assets-insurgencia.md`
> §9, GDD §§5.4/12.5 (sem cutscene longa; onboarding fazendo).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 220__biblioteca-capturas-mestra |
| Asset (pt-BR) | Biblioteca-mestra de capturas in-engine (acervo limpo p/ derivar trailer/teasers/GIF) |
| Categoria | vídeo |
| Onda de criação | bloco 220 (ver §Ordenação do template) |
| Prioridade | P0 |
| Depende de (IDs) | spikes de captura/dump 003–007; sistema único de sequências de 221–228 |
| Bloqueia (IDs) | exportações externas 229–239 (trailer, teasers, GIF/WebM, press-kit em vídeo) |
| Impacto no jogador | imersão (indireto: é a fonte de todo material público); legibilidade via captions do log |
| Esforço estimado | L — 1 gabarito de captura + 12 ilhas × sistemas, re-capturar a cada mudança visual relevante |
| Estado no repo hoje | ausente — categoria “vídeo” vazia na auditoria (síntese §0.2); cliente 100% procedural |

## 1. Objetivo e papel no jogo

Acervo **fora do cliente** de clipes limpos (sem HUD/debug) de 5–30 s por
ilha/sistema, em 1080p horizontal **e** vertical nativos (síntese §9), dos quais
derivam trailer/teasers/GIF/poster. Não é jogado, não embarca (síntese §11.3:
vídeo/masters não entram no cliente ≤100 MB).

- **Gatilho (comando de captura proposto, só dev):** modo-captura do cliente
  (`--captura <trilha> --sem-hud`) que carrega cenário/situação roteirizada do
  espelho local da sim e toca a trilha de câmera de 221–228 sem input do jogador.
  Nome exato do modo = **[NV]** até o spike 003–007 fechar a API de captura.
- **Plano-base:** câmera de apresentação (não gameplay) por trilha keyframe;
  saída de áudio diegético do cliente quando houver, senão mix offline.
- **Duração-alvo:** 5–30 s por clipe (síntese §9); cada clipe com ≥2 s limpos de
  cabeça/cauda p/ corte no trailer 229+.
- **Captions de evento do log:** cada clipe arquiva o log de eventos do espelho
  (tick + texto) → WebVTT pt-BR (síntese §9: Steam = open captions queimadas;
  YouTube = `.vtt`). Modelo §5.2 da síntese: `[alavanca — 1 de 3]`,
  `[a multidão silencia por 2 s]`, `[máquinas param]`.
- **Fallback:** se o dump determinístico falhar, captura de janela em tempo real
  + `Screenshot` quadro a quadro (ver §4); nunca vídeo de IA como canônico (§9).
- Se ausente: trailer/teaser teriam de nascer de frames avulsos — perde movimento,
  áudio diegético e captions sincronizadas.

Âncora ⚠️: o checkout atual tem `crates/sim/src/lib.rs` de 5 linhas (placeholder),
enquanto constantes citadas na síntese vêm de `origin/dev` (síntese §0.1) —
reconciliar antes de casar trilha a constante numérica. Nomes de evento do log
abaixo são **especificação proposta** ao espelho local, não API existente **[NV]**.

## 2. Direção (visual/sonora/de conteúdo)

Low-poly facetado, paleta por rota (síntese §8/GDD §13.3 [HIPÓTESE]): Corporação =
frio/ordenado/serial × Comuna = quente/manual/sobreposto; grupo ≥2 em tomadas,
nunca herói isolado (GDD §§5.4/13.5). **LOCKS:** gameplay real do cliente (sem
texto gerado por IA no plano, sem logo por IA), mesma luz/paleta do build
capturado, HUD desligado por padrão. **EXCLUDES:** magia/efeito fantástico,
marca real, referência a artista vivo, estética Paragon (GDD §13.1), gore.

## 3. Entregáveis (lista fechada)

1. `captura/gabarito-captura.md` — roteiro de sessão (build/hash, resolução, trilha,
   seed/comandos, quem capturou, data).
2. Por ilha (12): `captura/<ilha>/horizontal-1080p.mp4` (5–30 s, **master de arquivo,
   fora do pacote**) + `captura/<ilha>/vertical-1080x1920.mp4`.
3. Por sistema (6): entrar-desafio, sincronia-sucesso, sincronia-falha-gás,
   conversão-propaganda, greve, autogestão — idem horizontal+vertical (reusa 223–227).
4. Por clipe: `<stem>.pt-BR.vtt`, `<stem>.log.eventos.txt` (tick/hash/texto),
   `<stem>.poster.png` (1 frame 1920×1080 sem texto).
5. `captura/INDEX.md` — índice clipe→trilha→build→licenças dos assets em cena.

## 4. Especificações técnicas

- Captura still: `Screenshot` é componente que sinaliza captura neste frame;
  `Screenshot::primary_window()` + observer `save_to_disk(...)`; captura é
  assíncrona, entidade despawnada ao concluir **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html ·
  módulo https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/index.html
- Vídeo não embarca: sem módulo de vídeo na 0.20.1 **[EV]** (URLs do cabeçalho);
  dump de frames determinístico headless = **[NV]** (síntese §§9/13.3 — spike).
- Master externo proposto (§9): 1920×1080@30, H.264 ≥8 Mbps + AAC 48 kHz;
  codec de arquivamento = **[NV]** (síntese §13.9). Vertical nativo 1080×1920
  (não crop de horizontal) p/ teasers 230+.
- Câmera: controllers first-party (`free_camera`, `pan_orbit_camera`) são
  gated por feature e **off por default** na 0.20.1 **[EV]**
  https://docs.rs/bevy_camera_controller/0.20.1/bevy_camera_controller/ — a trilha
  própria não deve depender deles sem ligar a feature explicitamente.
- Confinar: cliente ≤100 MB/pacote ≤25 MB são tetos do *pacote de jogo*
  (síntese §§0.3/11.3); masters ficam em `docs/`/loja, fora de `assets/`.

## 5. Caminho de produção

1. Spike captura (003–007): `Screenshot` por frame + encode FFmpeg offline
   (ferramenta local, não embarcada) **ou** captura de janela; medir determinismo.
2. Congelar build (hash do workspace) e gabarito; montar situações roteirizadas
   com comandos do espelho local (ex.: 3 pares p/ sincronia, propaganda 120t).
3. Capturar horizontal+vertical; gerar `.vtt` do log; escolher poster.
4. Revisão em escala nativa (síntese §11.2 passo 13: smoke no cliente minimizado);
   arquivar master fora do pacote + linha no índice.
Greybox provisório: cubos/cilindros do cliente atual já servem à captura-teste;
final só após props/personagens P0 (síntese §12.3–12.4).

## 6. Licença e proveniência (ação obrigatória)

Captura = obra original do projeto (cena própria em cena) → sem crédito de
terceiros, **exceto** assets CC0/CC-BY visíveis em quadro: linha por asset no
manifesto (síntese §11.1: `id, caminho, tipo, estado, licenca_spdx, fonte_url,
autor, data_aquisicao, sha256, bytes, restricoes, tecnico{}, verificacao{}`) +
snapshot datado da licença em `LICENSES/`. Restrições que barram o pacote
(CC BY-SA/-NC/-ND, QAL como pacote público) valem também p/ o que aparece em
captura pública (síntese §0.4). Ferramentas de encode offline não entram no
pacote; se um dia embarcarem via `bevy_cutscene`, reauditar FFmpeg/patentes **[NV]**.

## 7. Acessibilidade e localização

Piso WCAG 2.2 SC 1.2.2 (nível A): legendas p/ todo áudio pré-gravado em mídia
sincronizada, incluídos sons não-fala **[EV]** EN
https://www.w3.org/TR/WCAG22/#captions-prerecorded + interpretação
https://www.w3.org/WAI/WCAG22/Understanding/captions-prerecorded.html · PT-BR
(tradução autorizada Ceweb.br) “1.2.2 Legendas (Pré-Gravadas)”
https://www.w3.org/Translations/WCAG22-pt-BR/ · FR “1.2.2 Sous-titres
(pré-enregistrés)” https://www.w3.org/Translations/WCAG22-fr/ .
Por clipe: `.vtt` pt-BR ≤2 linhas/evento c/ direção+emissor; sons sem fala
legíveis (`[gás lacrimogêneo — tossindo]`); sem informação só por cor (forma+número
no log). Onde o player não tiver legenda confiável, queimar open captions **[NV
player Steam — síntese §13.9; presumir que não há]**.
Termos estrangeiros glossados na 1ª ocorrência do material final (template §7).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Todo clipe do índice abre, tem 5–30 s, 30 fps, HUD/debug ausentes, ≥2 s limpos cabeça/cauda.
- [ ] Horizontal 1920×1080 e vertical 1080×1920 **nativos** (sem pillarbox/crop de outro).
- [ ] `.vtt` + log de eventos casam tick a tick com o áudio/evento (amostra 3 clipes).
- [ ] Poster sem texto por clipe; gabarito registra build/hash/data/autor.
- [ ] Nenhum asset em quadro sem linha no manifesto + snapshot de licença (§6).
- [ ] Nenhum arquivo de captura dentro do pacote do jogo (teto 25 MB preservado).

## 9. Riscos, alternativas e pendências [NV]

- Dump determinístico headless **[NV]** → fallback captura de janela (menos
  reproduzível; registrar no índice).
- `bevy_cutscene` p/ 0.20.1 **[NV]** → não adotar sem port+auditoria; arquitetura
  in-engine não depende dele.
- Âncora sim divergente (síntese §0.1) → reconciliar antes de congelar trilhas.
- Codec master de arquivamento e suporte a CC no player Steam **[NV]**.
