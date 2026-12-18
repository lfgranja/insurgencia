# 07 — Vídeo + distribuição (fatias 220–257, NÃO criadas/bloqueadas) — pesquisa 2026-12-13

> Subagente de pesquisa VÍDEO + DISTRIBUIÇÃO · Insurgência · 13/12/2026 · pt-BR.
> Leitura prévia obrigatória: `docs/research/2026-12-12-assets-insurgencia.md` §§9, 10 e
> 13.9–10, complementada pelos inventários locais de 12/12 em
> `assets/not-created/220-239__nao-criados-video.md` e
> `assets/not-created/240-257__nao-criados-distribuicao-auditoria.md`.
> **Nenhum vídeo foi gerado e nenhum outro arquivo foi editado por esta pesquisa.**
> Rótulos: **[EV]** verificado ao vivo na fonte primária em 13/12/2026 (URL + data na
> mesma linha/tabela) · **[NV]** não verificado — não usar como fato · **[EV local]**
> verificado no repositório em 13/12/2026.

## 0. Resumo executivo

- **Steam continua exatamente como em 12/12 [EV, 13/12/2026]:** Small 462×174 · Header
  920×430 · Main 1232×706 · Vertical 748×896 · Hero de biblioteca 3840×1240 PNG sem texto
  (safe area 860×380) seguem atuais em `partner.steamgames.com/doc/store/assets` e nas
  subpáginas `standard`/`libraryassets`. Não há dimensão nova desde ago/2024 na página
  consultada **[EV]**.
- **Vídeo continua fora do cliente e sem nenhum arquivo em disco [EV local, 13/12/2026]:**
  `find` por `*.mp4/*.webm/*.mov` em `assets docs tools` = **0**; o spike
  `tools/spike-captura/` segue só com `src/` + `Cargo.toml` (sem frame/MP4). O bloqueio
  de 12/12 (sem sistema de sequências/câmera roteirizada, sem gameplay capturável, sem
  key art 183, sem áudio 140–166) **permanece integralmente**.
- **Contagens de 12/12 revalidadas como estado, não promovidas:** vídeo (220–239) =
  18 BLOQUEADO (220–236, 239) + 2 NAO-CRIADO (237, 238); distribuição (240–257) =
  14 BLOQUEADO + 3 PARCIAL (252, 253, 256) + 1 NAO-CRIADO (257) **[EV local — inventários
  de 12/12 relidos em 13/12/2026; nenhum entregável novo localizado na rechecagem]**.
- **Três correções de leitura vs. 12/12** (detalhe na §5): (1) Shortcut Steam é
  **256×256**, não 512²; (2) o **microtrailer Steam é gerado automaticamente** pela Valve
  (6×1 s do 1º trailer) e **não é personalizável** — o corte de 6 s do 231 é teaser do
  projeto, não o microtrailer da loja; (3) dimensões tratadas em 12/12 como alvo `[NV]`
  ganharam fonte oficial ou foram desmentidas como exigência: invite-bg Discord
  1920×1080 **[EV]**, ícone Discord mínimo 128 (512² é múltiplo permitido, não exigido)
  **[EV]**, avatar YouTube sem px de upload mandatório na página oficial **[EV]**.

## 1. Vídeo/motion — ferramenta, legenda e acessibilidade

### 1.1 Bevy 0.20.1: sem loader/playback de vídeo **[EV, 13/12/2026]**

A lista de módulos e de feature flags do crate `bevy` 0.20.1 em
`https://docs.rs/bevy/0.20.1/bevy/` **não contém módulo de vídeo** (nada de
`bevy_video`/player/decoder). A feature `mp4` existe, mas é **só áudio**
(“MP4 audio format support (through `symphonia`); enables AAC”) — não é playback de
vídeo **[EV]**. Confirma a premissa da síntese §9/§13.9: sequências são câmeras
in-engine por evento da sim e vídeo é **produto de captura offline** (dump de frames →
encode FFmpeg), nunca asset embarcado no cliente. Crates terceiros de cutscene miram
Bevy ≤0.19 **[NV — não revalidados pou-a-pouco em 13/12; não adotar sem auditoria]**.

### 1.2 FFmpeg: burn-in (open captions) e WebVTT **[EV, 13/12/2026]**

- **Queimar legenda no frame:** filtros `subtitles` (“Draw subtitles on top of input
  video using the libass library”; exige build com `--enable-libass` + libavcodec/
  libavformat) e `ass` (limitado a ASS) em
  `https://ffmpeg.org/ffmpeg-filters.html#subtitles-1` **[EV 13/12/2026]**. É o caminho
  oficial para as **open captions queimadas do trailer Steam** (mudo-legível), conforme
  a decisão da síntese §9.
- **Legenda externa WebVTT:** demuxer WebVTT (kind `subtitles`/`captions`/`descriptions`/
  `metadata`) e conversão entre formatos de legenda em
  `https://ffmpeg.org/ffmpeg-formats.html` **[EV 13/12/2026]** — base do `.vtt` pt-BR do
  trailer YouTube e dos clipes de devlog/tutorial.
- **Local [EV local, 13/12/2026]:** `/usr/bin/ffmpeg` presente, versão **8.1.4**
  (em 12/12 a auditoria registrou 8.1.3 — divergência trivial de patch, §5);
  `hyperframes` **não instalado** (`which hyperframes` vazio), como em 12/12.

### 1.3 Hyperframes vs. Remotion (licença da ferramenta de cards/motion)

| Ferramenta | Licença verificada ao vivo | Consequência p/ 220–239 |
|---|---|---|
| **Hyperframes** (HeyGen) | **Apache-2.0**, `Copyright 2026 HeyGen, Inc.` — texto integral em `https://raw.githubusercontent.com/heygen-com/hyperframes/main/LICENSE` **[EV 13/12/2026]** | Pode compor cards/reframes/GIF/WebM/legendas queimadas do trailer sem licença proprietária. Ainda falta instalar/pinar a CLI localmente **[EV local 13/12/2026]**. |
| **Remotion** | **Não é OSI**: `LICENSE.md` institui Free License (indivíduo; empresa ≤3 empregados; non-profit; ou só avaliação) vs. Company License paga p/ quem não se enquadra — `https://raw.githubusercontent.com/remotion-dev/remotion/main/LICENSE.md` e página comercial `https://www.remotion.dev/license` **[EV 13/12/2026]** | O enquadramento jurídico do projeto Insurgência na Free License é **[NV]** (depende de tipo/tamanho da entidade e do uso). Sem esse enquadramento escrito, **não usar como ferramenta canônica** — a síntese §9 já mandava Hyperframes/FFmpeg. |

### 1.4 WCAG 2.2 SC 1.2.2 (legendas pré-gravadas) — o piso **[EV, 13/12/2026]**

“Captions are provided for all prerecorded audio content in synchronized media”
(identificar quem fala + sons não-fala significativos) —
`https://www.w3.org/WAI/WCAG22/Understanding/captions-prerecorded.html` **[EV 13/12/2026]**.
Técnicas suficientes citadas pela própria página: **G93** (open captions sempre visíveis
= o burn-in Steam), **G87/H95** (closed captions / pista `<track>` = o `.vtt` YouTube/
HTML) **[EV]**. Falhas típicas: **F8** (omitir diálogo/efeito importante) e **F75**
(publicar sem legenda o que a página não apresenta em texto) **[EV]**. Tradução p/ o
projeto: todo trailer/teaser/devlog/replay-exportado sai com (a) master queimado p/ Steam
e (b) `.vtt` pt-BR sincronizado a partir do log de eventos da sim (§5.2 da síntese) —
sons como `[alavanca — 1 de 3]`, `[gás lacrimogêneo — tossindo]` entram como legenda,
não só como áudio.

### 1.5 Spec oficial do trailer Steam **[EV, 13/12/2026]**

Fonte: `https://partner.steamgames.com/doc/store/trailer` **[EV 13/12/2026]**.

| Item | Oficial Steam |
|---|---|
| Upload | Maior resolução disponível **até 1920×1080**, 30/29.97 ou 60/59.94 fps, **bitrate alto (5000+ Kbps)**, contêiner `.mov/.wmv/.mp4`; **H.264 + AAC preferidos**; 16:9 preferido (4:3 aceito); áudio transc sistema p/ estéreo; sample rate **44 ou 48 kHz** (causa comum de falha) |
| Preset sugerido pela Valve | H.264 **20 Mbps** + AAC estéreo **192 Kbps** (Adobe Media Encoder presets) |
| Boas práticas cobradas | 1º trailer = **gameplay primeiro** (com HUD visível); pensar no espectador **sem áudio** e com <10 s p/ impressionar na Discovery Queue |
| Categorias | General/Cinematic · Teaser · Gameplay · Interview/Dev Diary; os **2 primeiros trailers válidos** aparecem antes dos screenshots |
| Pôster/thumbnail automáticos | Steam gera pôster **600×380** e thumbnail **232×130** |
| Poster/thumbnail customizáveis | Só um **frame do próprio vídeo**, **1920×1080** `.jpg/.png`; evitar texto |
| **Microtrailer** | Vídeo **looping de 6 s gerado automaticamente** pela Steam a partir do **primeiro vídeo** da loja (6 clipes de 1 s costurados). **Não é personalizável** |

Leitura p/ o 229/231: a meta interna da síntese §9 (1920×1080@30, H.264 ≥8 Mbps + AAC
48 kHz) é **mais estrita que o piso oficial de 5 Mbps** e, portanto, compatível — mas o
“corte de 6 s” do projeto **não controla** o microtrailer exibido nos hubs Steam; quem
controla é a escolha/edição do 1º trailer. Suporte a legendas/CC fechadas no player
Steam: a página de trailer **não documenta** trilha de legenda **[NV — manter a
presunção de 12/12: open captions queimadas]**.

## 2. Distribuição — dimensões revalidadas na fonte do dono (13/12/2026)

### 2.1 Steam — loja, biblioteca, eventos, ícones e regras

Fontes: `https://partner.steamgames.com/doc/store/assets` (visão geral),
`.../doc/store/assets/standard`, `.../doc/store/assets/libraryassets` e
`.../doc/store/assets/rules` — todas **[EV 13/12/2026]**.

| Canal/asset | Dimensão/regra oficial | Obrig. |
|---|---|---|
| Header Capsule | **920×430** (menores geradas) | ✔ |
| Small Capsule | **462×174** (gera 120×45 e 184×69); logo legível a 120×45, quase preenchendo a cápsula | ✔ |
| Main Capsule | **1232×706** | ✔ |
| Vertical Capsule | **748×896** | ✔ |
| Screenshots | **≥1920×1080, 16:9; mínimo 5**; só gameplay real (sem concept/cinematática/prêmios/copy); versões localizadas por sufixo de idioma; ≥4 marcadas “suitable for all ages” p/ aparecer na frente | ✔ |
| Page Background | **1438×810**, sutil; sem upload, Steam deriva do último screenshot | opcional |
| Bundle Header | **707×232** (só se houver bundle) | opcional |
| Library Capsule | **600×900** (meia 300×450 gerada); só arte + logo (+subtítulo) | ✔ |
| Library Header | **920×430** (sem ele, usa a Header da loja) | ✔ |
| **Library Hero** | **3840×1240 PNG** (meia 1920×620 gerada); **zero texto**; safe area central **860×380** sem corte | ✔ |
| Library Logo | PNG transparente, **1280 larg. e/ou 720 alt.** (no mínimo um dos dois); só logotipo (+logomarca) | ✔ |
| Shortcut Icon | **256×256** `.ico` ou `.png` (Steam gera o `.ico` a partir do PNG) — **corrige o “512²” da síntese §10** | ✔ |
| App Icon | **184×184 JPG** | ✔ |
| Event Cover | **800×450** (arte + copy do evento) | ✔ p/ evento |
| Event Header | **1920 larg. × 622** (ver template de corte) | opcional |
| Regras de cápsula (desde 1º/set/2022) | Base = só arte + nome (+subtítulo oficial): sem notas de review, prêmios, desconto, CTA ou texto promocional; texto de update/evento **só via Artwork Override ≤14 dias, localizado** em todos os idiomas do jogo; arte PG-13 | — |

**Resposta direta à pergunta da tarefa:** sim, **462×174 / 920×430 / 1232×706 /
748×896 / hero 3840×1240 continuam atuais em 13/12/2026 [EV]** — e a página reforça:
“Old dimensions are no longer accepted” desde ago/2024 **[EV]**.

### 2.2 itch.io, GitHub, Discord, YouTube, Twitch, Telegram, OG/MDN

| Canal | Dimensão/regra oficial (fonte do dono) | Status da dimensão |
|---|---|---|
| **itch.io — cover** | Proporção **315:250**; mínimo 315×250, **recomendado 630×500**; screenshots: 3–5 recomendados — `https://itch.io/docs/creators/getting-started` **[EV 13/12/2026]** (a antiga URL `adding-a-cover-image` retorna 404; o conteúdo vive hoje no getting-started) | EV |
| **GitHub — social preview** | PNG/JPG/GIF **<1 MB**; mínimo 640×320, **1280×640 p/ melhor exibição**; fundo sólido recomendado — `https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview` **[EV 13/12/2026]** (URL antiga `about-social-previews` = 404) | EV |
| **Discord — ícone do servidor** | Mínimo **128×128**; recorte em múltiplos de 128 (256, 384, 512…) — `https://support.discord.com/hc/en-us/articles/204849977-How-do-I-create-a-server` **[EV 13/12/2026]**. O “512²” do briefing 246 é alvo de produção válido, **não exigência** | EV (mínimo) / alvo 512 = projeto |
| **Discord — banner do servidor** | ≥**960×540** 16:9 (1920×1080 aceito e redimensionado); topo de **48 px** simples; **evitar logo/texto**; exige **Boosting Nível 2** (animado = Nível 3; parceiros Discord dispensam boost) — `https://support.discord.com/hc/en-us/articles/360028716472-Server-Banners` **[EV 13/12/2026]** | EV |
| **Discord — invite background** | **1920×1080 JPG/PNG, obrigatório**; sem logo/texto (recomendado), sem GIF/animação; centro coberto pelo popup — manter área-chave fora do centro; exige **Boosting Nível 1** — `https://support.discord.com/hc/en-us/articles/4415841146391-Server-Invite-Background` **[EV 13/12/2026]** | EV (era `[NV]` em 12/12) |
| **Discord — Server Profile** | Banner do perfil é **cor** (extraída do ícone), não imagem enviada; página atualizada em 2025 — `https://support.discord.com/hc/en-us/articles/30715364399511-Server-Profile` **[EV via índice oficial, 13/12/2026]** | EV |
| **YouTube — banner do canal** | Mínimo **2048×1152** 16:9; **safe area de texto/logo 1235×338 na dimensão mínima**; recomendado **2560×1440**; ≤**6 MB**; sem molduras — `https://support.google.com/youtube/answer/10456525` **[EV 13/12/2026]**. A safe area exata em 2560×1440 **não é publicada** nessa página: conferir no preview/crop do Studio **[NV p/ px exato em 2560]** | EV |
| **YouTube — foto de perfil** | JPG/GIF/BMP/PNG (sem GIF animado), ≤**15 MB**, renderiza a **98×98** — mesma URL acima **[EV 13/12/2026]**. Nenhum “800×800 de upload” é exigido na página oficial (o 800² do briefing 247 segue alvo de produção) **[NV como exigência]** | EV |
| **YouTube — watermark** | Quadrado ≥**150×150**, <1 MB — mesma URL **[EV 13/12/2026]** | EV |
| **YouTube — thumbnail de vídeo** | Recomendado **3840×2160**, 16:9, mínimo 640 larg.; JPG/PNG; desktop ≤50 MB — `https://support.google.com/youtube/answer/72431` **[EV 13/12/2026]** | EV |
| **YouTube — thumbnail de Shorts** | Recomendado **2160×3840**, 9:16, mínimo 640 alt.; JPG/PNG ≤50 MB (desktop) — mesma URL **[EV 13/12/2026]**. **Não confundir com o vídeo do Short** (abaixo) | EV |
| **YouTube — vídeo Shorts** | Quadrado ou vertical, **≤3 min** (uploads ≥15/out/2024), máx. **1080p** — `https://support.google.com/youtube/answer/15424877` e `.../answer/10059070` (“maximum resolution of 1080p”) **[EV 13/12/2026]**. Logo, **1080×1920 é derivado** de 9:16@1080p, não um pixel mandatório publicado **[EV como teto; NV como exigência exata]**. Short >1 min com claim de copyright ativo é **bloqueado globalmente** **[EV]** — validação tardia da cautela “≤60 s” da síntese §9 p/ música com claim | EV/NV |
| **Twitch — foto de perfil** | **256×256** máx., ≤10 MB, GIF/JPG/PNG — índice oficial `help.twitch.tv` (Account Settings) **[EV via índice, 13/12/2026; fetch direto retornou “CSS Error”]** | EV* |
| **Twitch — banner de perfil** | Recomendado **1200×480**; alturas ≠480 são escaladas p/ 480 e a arte estica em telas largas — concentrar à esquerda — `help.twitch.tv` (Channel Page Setup) **[EV via índice, 13/12/2026; idem ressalva de fetch]** | EV* |
| **Twitch — imagem offline (video player banner)** | “1920×1080 com texto no centro” aparece em snippet antigo do help; **não revalidado ao vivo** em 13/12 (fetch do help falhou) | **[NV]** |
| **Telegram — foto animada de perfil** | Vídeo MPEG4 quadrado até **1080×1080**, **800×800 recomendado** — `https://core.telegram.org/api/files` **[EV 13/12/2026]**. Para foto estática a página não manda px de upload (o servidor gera tamanhos 100/320/800/1280/2560) — o “post 1280” do briefing 249 segue **[NV]** | EV parcial / NV |
| **Facebook OG — `og:image`** | Mín. 200×200; ≤**8 MB**; **≥1200×630** p/ alta resolução (mín. p/ posts grandes 600×315); proporção **1.91:1** — `https://developers.facebook.com/docs/sharing/webmasters/images/` **[EV 13/12/2026]** | EV |
| **MDN — favicon/ícones** | `<link rel=icon>`/ `apple-touch-icon` com atributo `sizes`; SVG `sizes=any`; exemplos 180×180 (touch) etc.; **sem px mandatório único** — `https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link` **[EV 13/12/2026]** | EV |

\* Twitch: as páginas `help.twitch.tv` retornaram erro de CSS no fetch direto em
13/12/2026; os valores acima vêm do índice oficial do próprio domínio. Tratados como
**[EV com ressalva de método]** — revalidar no painel antes de exportar, como já mandava
a síntese §13.10. Itens que eram **[NV]** em 12/12 e **seguem [NV]**: banner itch,
foto estática/post Telegram, offline Twitch, capa LinkedIn, splash Reels/X/Mastodon,
px exatos de imagem em 2560×1440 no YouTube, safe area de Shorts.

## 3. O que continua NÃO-CRIADO / BLOQUEADO (220–257)

### 3.1 Vídeo (220–239) — rechecagem local 13/12/2026 **[EV local]**

Método reproduzível: `find assets docs tools \( -iname '*.mp4' -o -iname '*.webm' -o
-iname '*.mov' \)` → **0 arquivos**; `tools/spike-captura/` só com `src/` + `Cargo.toml`;
`assets/core/ui/marca/*lockup*` existe (insumo do 237); `which ffmpeg` = presente,
`which hyperframes` = ausente. Nenhum ID mudou de status desde 12/12.

| Grupo | IDs | Status 13/12 | Bloqueador-raiz |
|---|---|---|---|
| Biblioteca de capturas | 220 | **BLOQUEADO** | Spike 006 sem frames validados; sem sistema de câmera roteirizada no cliente |
| Sequências in-engine | 221–228 (loop-título, vinhetas×12, entrar-desafio, sincronia/gás, conversão, greve, autogestão, vitória/derrota) | **BLOQUEADO** | Sem o sistema único 221; ambiente 080–095, props 040–051, VFX 055–066, clipes 030–035 e telas 207–218 ausentes — **não há gameplay capturável** |
| **Trailer principal** | **229** | **BLOQUEADO** | Depende de 220–228 + logo + áudio 140–166; 0 takes aprovados |
| **Teasers** | **230** (15 s vert./horiz.) | **BLOQUEADO** | Sem master 229 p/ reframing |
| Cortes/micro | 231 (6 s/30 s) | **BLOQUEADO** | Sem master; e o microtrailer Steam é auto-gerado (§1.5) |
| Devlog / tutoriais / replay→vídeo | 232, 233, 234 | **BLOQUEADO** | Sem biblioteca 220, sem replay, sem molde Hyperframes montado |
| GIF/WebM docs, pôster/thumbnail do trailer | 235, 236 | **BLOQUEADO** | Sem master pré-cards de onde extrair/lopar |
| Sting de logo + end slate | 237 | **NAO-CRIADO** (único vídeo destravável) | Logo-mestre **existe**; falta compor (Hyperframes a instalar/pinar **ou** FFmpeg sobre o SVG-mestre) |
| Tokens de motion de UI | 238 | **NAO-CRIADO** | `tokens.json` sem seção motion; arquivo criável já, consumo pleno aguarda 220–228 |
| Kit de imprensa (vídeo) | 239 | **BLOQUEADO** | Nenhum arquivo aprovado p/ curar (229–237) |

### 3.2 Distribuição (240–257) — estado revalidado **[EV local, 13/12/2026]**

Rechecagem: 0 arquivos `*key-art*`/`*capsula*`/`*presskit*`/shots-mestres em
`assets/docs/tools`; marca 002 presente em disco (não mesclada). Mantêm-se as
contagens de 12/12: **240–251 e 254–255 BLOQUEADO; 252, 253, 256 PARCIAL; 257
NAO-CRIADO; 0 CRIADO**.

| ID | Entregável (spec oficial §2) | Status | Depende de (bloqueador) |
|---|---|---|---|
| 240 | Masters: logos 2048, símbolo 512/32, **key-art-limpa** + hero 3840×1240, screenshots ≥1920×1080 rotulados PT/EN, fact sheet | BLOQUEADO | **183 key art (ausente) + 220 capturas (ausente)** |
| 241 | **Cápsulas Steam loja** 462×174 / 920×430 / 1232×706 / 748×896 / bg 1438×810 + ≥5 screenshots | BLOQUEADO | 240 (⟵ 183+220) |
| 242 | **Steam biblioteca**: 600×900, 920×430, **hero 3840×1240 safe 860×380**, logo 1280/720, shortcut **256²**, appicon 184² | BLOQUEADO | 183/240; hero sem texto exige key art limpa |
| 243 | Steam eventos/overrides 800×450 / 1920×622 (override ≤14 d localizado) | BLOQUEADO | 241 |
| 244 | itch: cover **630×500** (315:250), 3–5 shots, trailer embed | BLOQUEADO | 240 + trailer 247 |
| 245 | GitHub: social preview **1280×640 <1 MB**, avatar, hero README | BLOQUEADO | 240/188 |
| 246 | Discord: ícone (mín. 128; alvo 512), banner ≥960×540 (boost 2), invite **1920×1080** (boost 1) | BLOQUEADO | 240 + decisão de abrir servidor/boost |
| 247 | YouTube: banner 2560×1440 safe 1235×338@2048, thumbs 3840×2160 / Shorts-thumb 2160×3840, Shorts ≤3 min 1080p | BLOQUEADO | 220–239 + 240; canal público `[NV]` |
| 248 | Twitch: perfil 256², banner 1200×480, offline `[NV]`, painéis | BLOQUEADO | 240; canal `[NV]` |
| 249 | Telegram: foto (animada 800×800 rec.), posts key-art/captura | BLOQUEADO | 240; canal/post `[NV]` |
| 250 | **Press kit**: fact sheet PDF+PNG, logos, key-art + hero 3840×1240, 8+ shots, `presskit.zip` | BLOQUEADO | 240+242 |
| 251 | Ligas/servidores: cartaz A4, certificado, one-pager, post-resultado | BLOQUEADO | 240 + canais 243/246/249; sem rede/lobby real |
| 252 | Site/OG 1200×630 ≤8 MB + favicon/touch + diagramas | PARCIAL | Favicon 008 existe; OG/diagramas aguardam 183/240; sem `site/` |
| 253 | Badges estáticos (CI/licença/versão com fonte+data) | PARCIAL | Dados do repo existem; 0 badges, sem README raiz |
| 254 | Checklist de publicação + script de dims fail-closed | BLOQUEADO | 240–253 |
| 255 | Auditoria final do pacote (manifesto mesclado + validador exit 0) | BLOQUEADO | 003 + 257 + inventário completo |
| 256 | Revisão anual de licenças/fontes (snapshot datado por fonte) | PARCIAL | Snapshots em disco não mesclados; sem relatório/ciclo |
| 257 | Correção `COPYRIGHT.txt` (terceiros OFL/Kenney) + baterias do manifesto | NAO-CRIADO | Parágrafo corretivo já executável; gerador aguarda 003 |

### 3.3 Cadeia de dependências (o que destrava o quê)

```
002 logo (existe) ──┐
183 key art ────────┼─► 240 masters ─► 241/242 cápsulas-steam, 244 itch, 245 github,
220 capturas ───────┘        │        246 discord, 247 youtube, 248 twitch,
m (frames gameplay)          │        249 telegram, 250 press-kit, 252 OG
                             │
spike 006 validado ─► 221 sistema de sequências ─► 222–228 ─► 229 TRAILER ─► 230/231/235/236
        ▲ (ambiente 080–095, props 040–051, VFX 055–066, áudio 140–166 são pré-requisitos de filmagem)
237 sting (logo existe — destravável já, sem gameplay) · 238 motion tokens (spec já escrevível)
```

Em linguagem simples: **sem gameplay capturável (220) não há trailer/teaser nem
screenshots honestos; sem key art (183) não há cápsula, hero, cover, OG nem press kit
que não seja placeholder derivado da marca 002.** Placeholder com logo sobre frame
procedural pode existir como rascunho interno marcado “provisório — não publicar”
(briefing 241), mas não satisfaz as regras Steam (screenshots = gameplay real) **[EV]**.

## 4. O que NÃO fazer com base nesta pesquisa

- Não tratar o corte de 6 s do projeto como “o microtrailer Steam”: ele é automático.
- Não vender 1080×1920 como “exigência oficial de pixel do Shorts”: o oficial é
  quadrado/vertical ≤3 min @1080p máx.; 2160×3840 é a **thumbnail** do Short.
- Não copiar px de banner/avatar de blog: usar a tabela §2, com safe area conferida no
  preview do dono (YouTube Studio, painel Steam, crop de ícone Discord).
- Não embarcar Remotion na cadeia canônica sem enquadramento escrito da Free License.
- Não embarcar vídeo/master no cliente/pacote (síntese §11.3): vídeo vive em loja/docs.

## 5. Divergências vs. 12/12/2026 (síntese §§9, 10, 13.9–10 + briefings)

| # | Tema | 12/12 dizia | 13/12 ao vivo | Veredito |
|---|---|---|---|---|
| 1 | Steam capsulas/hero | 462×174, 920×430, 1232×706, 748×896, hero 3840×1240 (desde ago/2024) | Idêntico nas 3 páginas oficiais | **Sem divergência — confirmado [EV]** |
| 2 | Shortcut Steam | “Shortcut 512²” (síntese §10) | **256×256** .ico/.png (Steam gera .ico) | **Divergência: corrigir p/ 256²** |
| 3 | Trailer Steam bitrate | “H.264 ≥8 Mbps” (meta do projeto, síntese §9) | Piso oficial **5000+ Kbps**; preset Valve 20 Mbps/192 Kbps AAC | Meta do projeto é mais estrita e compatível — **não é o piso oficial** |
| 4 | Microtrailer 6 s | Corte 6 s tratado como entregável (231) | **Auto-gerado** pela Steam do 1º trailer; não personalizável | **Divergência de premissa: 231 vira teaser, não controle do micro** |
| 5 | CC no player Steam | `[NV]` presumir que não há (§13.9) | Página de trailer continua sem documentar CC | **Segue [NV]; presunção mantida** |
| 6 | Shorts px | “Shorts 2160×3840” (§10) / teaser 1080×1920 (§9) | Vídeo: quadrado/vertical ≤3 min, máx. 1080p; **thumb** Shorts 2160×3840 | **Esclarecimento: 2160×3840 = thumbnail, não vídeo** |
| 7 | YouTube avatar 800² | Alvo `[NV]` no briefing 247 | Página oficial: ≤15 MB, render 98×98, sem px exigido | **800² segue alvo, não exigência [NV]** |
| 8 | Discord ícone/invite | Ícone 512² `[NV]`; invite 1920×1080 `[NV]` (auditoria 240–257) | Ícone: mín. **128** (512 é múltiplo OK); invite: **1920×1080 obrigatório** (boost 1) | **Invite promovido a [EV]; ícone 512 rebaixado a alvo** |
| 9 | Twitch px | Todos `[NV]` painel (§13.10 / briefing 248) | Perfil 256² e banner 1200×480 no índice oficial; offline segue `[NV]`; fetch direto falhou (CSS Error) | **Parcialmente resolvido, com ressalva de método** |
| 10 | URLs itch/GitHub | `itch.io/docs/creators` genérico; doc GitHub citada sem URL quebrada | `adding-a-cover-image` e `about-social-previews` = **404**; conteúdo nas URLs atuais da §2.2 | **Trocar URLs; dimensões inalteradas** |
| 11 | Bevy “sem vídeo” | Sem módulo/loader (§0.3/§9) | Lista 0.20.1 sem módulo de vídeo; feature `mp4` = **áudio** symphonia | **Confirmado e precisado** |
| 12 | Hyperframes/Remotion | Hyperframes Apache-2.0 [EV]; Remotion source-available `[NV]` enquadramento | Hyperframes Apache-2.0 `Copyright 2026 HeyGen` [EV]; Remotion Free License ≤3/non-profit/indivíduo detalhada | **Hyperframes confirmado; Remotion continua `[NV]` quanto ao enquadramento do projeto** |
| 13 | FFmpeg local | 8.1.3 (auditoria 12/12) | 8.1.4; hyperframes segue ausente | Divergência trivial de patch |
| 14 | Estado 220–257 | 18+14 bloqueados etc. (12/12) | Rechecagem 13/12: 0 vídeos, spike sem frames, 0 key-art/cápsulas | **Sem mudança de status** |

## 6. Fontes primárias consultadas ao vivo (todas com data de acesso 13/12/2026)

- Steamworks: `https://partner.steamgames.com/doc/store/assets` ·
  `.../doc/store/assets/standard` · `.../doc/store/assets/libraryassets` ·
  `.../doc/store/assets/rules` · `https://partner.steamgames.com/doc/store/trailer`
- itch.io: `https://itch.io/docs/creators/getting-started`
- GitHub Docs: `https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview`
- Discord Support: `.../articles/204849977-How-do-I-create-a-server` ·
  `.../articles/360028716472-Server-Banners` ·
  `.../articles/4415841146391-Server-Invite-Background` ·
  `.../articles/30715364399511-Server-Profile` (domínio `support.discord.com`)
- YouTube Help: `https://support.google.com/youtube/answer/10456525` (branding) ·
  `.../answer/72431` (thumbnails) · `.../answer/15424877` (Shorts 3 min) ·
  `.../answer/10059070` (Shorts 1080p máx.)
- Twitch Help: `help.twitch.tv` (Channel Page Setup / Account Settings) — via índice
  oficial; fetch direto com CSS Error em 13/12/2026 **[NV p/ offline]**
- Telegram Core: `https://core.telegram.org/api/files`
- Meta/OG: `https://developers.facebook.com/docs/sharing/webmasters/images/`
- MDN: `https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link`
- FFmpeg: `https://ffmpeg.org/ffmpeg-filters.html` (subtitles/ass) ·
  `https://ffmpeg.org/ffmpeg-formats.html` (WebVTT)
- Bevy: `https://docs.rs/bevy/0.20.1/bevy/` (módulos + features; `mp4` = áudio)
- Hyperframes: `https://raw.githubusercontent.com/heygen-com/hyperframes/main/LICENSE`
- Remotion: `https://raw.githubusercontent.com/remotion-dev/remotion/main/LICENSE.md` ·
  `https://www.remotion.dev/license`
- WCAG 2.2: `https://www.w3.org/WAI/WCAG22/Understanding/captions-prerecorded.html`
- Locais: `docs/research/2026-12-12-assets-insurgencia.md` §§9, 10, 13.9–10;
  `assets/not-created/220-239__nao-criados-video.md`;
  `assets/not-created/240-257__nao-criados-distribuicao-auditoria.md`;
  `find`/`which`/`ls` executados em 13/12/2026 (0 vídeos; spike sem frames; ffmpeg 8.1.4).

*Fim — 07-video-distribuicao. Nenhum vídeo gerado; próximo passo destravável sem gameplay:*
*237 (sting sobre o logo-mestre existente) e a spec do 238.*
