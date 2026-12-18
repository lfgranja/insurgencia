# 188 — Masters sociais: OG e GitHub preview

| Campo | Valor |
|---|---|
| ID / arquivo | 188__masters-sociais-og-github |
| Asset (pt-BR) | Imagens sociais mestras: Open Graph 1200×630 e GitHub social preview 1280×640 |
| Categoria | distribuição |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | **183** (key art hero sem texto); lockup 001–002/187; repositório público |
| Bloqueia (IDs) | 240–254 (loja/press kit reusam os masters); README (site/docs) |
| Impacto no jogador | identidade fora do jogo — link compartilhado legível e correto |
| Esforço estimado | S — crops + tags; gargalo é o 183, não este ID |
| Estado no repo hoje | ausente (nenhum OG/preview; `icon.svg` é legado Godot) |

## 1. Objetivo e papel no jogo

Quando o link do Insurgência é compartilhado (rede social, Discord, GitHub), o cartão de preview
é a primeira imagem pública do projeto. Este ID produz os dois masters a partir da key art
limpa (183) + lockup vetorial separado (187.8): **OG 1200×630** p/ web/redes e **GitHub social
preview 1280×640 <1 MB**. Sem eles: preview genérico (avatar+texto do repo, conforme docs do
GitHub) e OG sem imagem — link "quebrado" (skill `image`: nenhuma OG = link sem preview).

## 2. Direção (visual/sonora/de conteúdo)

Crop 1.91:1 (1200×630) centrado na Ilha Central com lockup pequeno legível em miniatura mobile;
GitHub 1280×640 (2:1) com fundo sólido (recomendação expressa das docs p/ transparência).
Texto só do lockup vetorial — **nunca** lettering gerado por IA sobre a arte.

**LOCKS:** dimensões/arquivos das docs oficiais (§4/§6); fundo sólido no preview GitHub.
**EXCLUDES:** texto de IA; logo desenhado por modelo; screenshot com UI alheia; marca de terceiro.

### Prompt-brief completo — apenas se faltar arte-base (rascunho SEM texto)

> **ROLE/PURPOSE:** fundo alternativo p/ cartão social (só se o 183 atrasar).
> **SUBJECT:** ilha central de gesso com três pontes para ilhas menores, grupos pequenos em
> tarefa, céu limpo.
> **VIEW:** wide frontal levemente alta, centro ocupado pela ilha central.
> **ART DIRECTION:** low-poly facetado dessaturado, paletas §13.3, luz difusa.
> **GAME-SCALE READ:** centro legível a 320 px de largura (miniatura de chat).
> **TECHNICAL OUTPUT:** 2:1 opaco.
> **LOCKS:** centro livre de texto, fundo sólido.
> **EXCLUDE:** **texto, logo, letras, marca d'água, assinatura**, herói isolado, moldura.

## 3. Entregáveis (lista fechada)

| # | Peça | Export (dimensão verificada) | Tags/uso |
|---|---|---|---|
| 1 | OG master | PNG/JPG **1200×630**, ≤8 MB | `og:image` + `og:image:width=1200` `og:image:height=630` `og:image:alt="…"`; `twitter:card=summary_large_image` |
| 2 | GitHub preview | PNG/JPG/GIF **1280×640, <1 MB** | upload em Settings → Social preview (repo público) |
| 3 | OG variante escura | JPG 1200×630 | capa de link em modo escuro de clientes que ignoram alpha |
| 4 | README hero | PNG ≤10 MB (teto de mídia do GitHub citado na síntese §10) | topo do README, com `alt` adjacente |

`alt_text` OG (curto, sem keyword-stuffing): "Arquipélago das três rotas convergindo à ilha
central de Insurgência, com grupos de trabalhadores em cada ilha. Jogo FOSS de código aberto."
(`og:image:alt` é o atributo — Meta documenta as tags de dimensão na mesma página, §6.)

## 4. Especificações técnicas (verificadas ao vivo)

- **Meta/Open Graph** **[EV]** https://developers.facebook.com/docs/sharing/webmasters/images/ :
  mínimo 200×200 px; arquivo ≤8 MB; recomendado ≥1200×630 px (mínimo 600×315 p/ posts grandes);
  razão ≈1.91:1 p/ não cortar no Feed; usar `og:image:width`/`og:image:height` p/ pré-cache;
  trocar imagem exige **URL nova** (cache por URL) e re-scrape no Sharing Debugger.
- **GitHub** **[EV]** https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview
  (e versão ES **[EV]** https://docs.github.com/es/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview ):
  PNG/JPG/GIF **<1 MB**; recomendado ≥640×320, **1280×640** p/ melhor exibição; transparência
  suportada mas fundo sólido recomendado; só de repositório **público**.
- Otimização (skill `image`): JPEG/WebP p/ foto-arte, dimensões explícitas, `alt` descritivo.
  (WebP em OG: aceitação por crawler **[NV]** — master é PNG/JPG até provar.)

## 5. Caminho de produção

1. Crop do mestre 183 (Inkscape, guias 1.91:1 e 2:1) + lockup vetorial 187.8 por cima.
2. Export 1200×630 (OG) e 1280×640 <1 MB (GitHub); conferir peso/dimensões com script.
3. Publicar OG em URL estável versionada por hash (troca = URL nova, docs Meta §4); inserir
   tags no site/docs; validar no Sharing Debugger (Facebook) e no preview do GitHub.
4. Subir GitHub preview (Settings → Social preview → Upload).
5. Manifesto dos derivados (fonte: 183#mestre, hash, data) — fora do cliente.

## 6. Licença e proveniência (ação obrigatória)

- Arte-base sob a cessão do **183** (CC0-1.0 ou CC BY 4.0, conforme aquele ID) — os masters
  herdam a licença da fonte; registrar a herança no manifesto, sem licença nova.
- Lockup/fontes OFL herdadas do 187: Anton **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb · Oswald **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb · Archivo **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb ; Bebas OFL **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb (glifos [NV]).
- **Inkscape** (crops): obra do criador **[EV]** https://inkscape.org/about/license/ · pt-BR
  https://inkscape.org/pt-br/sobre/licenciamento/ .
- Regras de plataforma são **especificação técnica**, não licença de conteúdo: Meta **[EV]**
  https://developers.facebook.com/docs/sharing/webmasters/images/ · GitHub EN **[EV]** (URL do
  §4) · GitHub ES **[EV]** (URL do §4) — pesquisado ao vivo em EN+ES (PT-BR: mesma página via
  `/pt-br/` não verificada aqui = [NV] de URL localizada, sem impacto no spec).
- Nenhum material WPA/Commons nos masters (só arte própria do 183).

## 7. Acessibilidade e localização

- `og:image:alt` presente (item 1) com a frase do §3; README hero com `alt` adjacente.
- Lockup legível em miniatura de chat (320 px) — teste §8; contraste do lockup sobre fundo
  ≥4,5:1 na faixa inferior.
- Texto do cartão é pt-BR (lockup); variantes EN são do bloco 240–254 com screenshots rotulados.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Arquivos: OG 1200×630 ≤8 MB; GitHub 1280×640 <1 MB — medidos por script, não "no olho".
- [ ] Tags `og:image*` + `og:image:alt` no HTML publicado; Sharing Debugger sem erro.
- [ ] Preview visível ao colar o link do repo (teste manual registrado com data no manifesto).
- [ ] Miniatura 320 px: Ilha Central + lockup reconhecíveis; zero texto de IA.

## 9. Riscos, alternativas e pendências [NV]

- Cache por URL (Meta): trocar arte sem trocar URL **não** atualiza shares antigos — versionar.
- Aceitação de WebP/AVIF pelos crawlers: **[NV]** — master fica PNG/JPG.
- Se o 183 atrasar: masters provisórios com frame in-engine **marcados como greybox no manifesto**
  (não canonizar como identidade final).
- Dimensões de outros canais (banner itch, foto Telegram etc.) são [NV] (síntese §10) — fora
  deste ID, não copiar de blog.
