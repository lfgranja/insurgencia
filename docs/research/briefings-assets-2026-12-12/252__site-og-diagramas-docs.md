# 252 — Site/docs: OG image, favicon/touch icons e diagramas

| Campo | Valor |
|---|---|
| ID / arquivo | 252__site-og-diagramas-docs |
| Asset (pt-BR) | OG image do site, conjunto favicon/touch e diagramas SVG da documentação |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 (OG/favicon) · P2 (diagramas) |
| Depende de | 002 (logo), 183 (key art), 188 (masters sociais), 240 (masters); favicon conjunto = 008 (export da marca) |
| Bloqueia | 245 (preview coerente), 250 (página do press kit), 254 |
| Impacto no jogador | identidade/acessibilidade (preview ao compartilhar + ícones + docs legíveis) |
| Esforço estimado | M — 1 OG + conjunto de ícones + família de diagramas |
| Estado no repo hoje | ausente (`icon.svg` Godot legado a aposentar) |

## 1. Objetivo e papel no jogo

Superfície pública web: card ao compartilhar o link (OG), ícone na aba/tela inicial
(favicon/touch) e diagramas fonte dos SVG na documentação (arquitetura sim→cliente).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** OG a partir da key art de 183 + logo de 002; símbolos de 002 no favicon (teste 16 px); diagramas com tokens de UI (010–024).
- **EXCLUDES:** OG com texto essencial só na imagem sem `og:image:alt`; favicon = robô Godot legado; diagrama pixelado sem fonte SVG.

## 3. Entregáveis (lista fechada)

1. `site/og-1200x630.jpg` (+ `.png` mestre) + tags `og:image`, `og:image:width/height`, `og:image:alt`.
2. `site/favicon.ico` (16/32/48), `favicon.svg` (`sizes="any"`), `apple-touch-icon-180.png`, `android-chrome-192.png`, `android-chrome-512.png`, `site.webmanifest` (192/512).
3. `docs/diagramas/*.svg` mestres + PNG ~2400 px claro/escuro (arquitetura, pipeline de assets, fluxo SDD) com `role="img"`/`<title>`.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| OG image | ≥1200×630 recomendado; mínimo p/ posts grandes 600×315; proporção ≈1.91:1; arquivo ≤8 MB; mínimo absoluto 200×200 | [EV] https://developers.facebook.com/docs/sharing/webmasters/images/ |
| OG alt | `og:image:alt` descreve a imagem | projeto/Meta OG |
| Favicon | `<link rel="icon" sizes="any/...">`; `apple-touch-icon` com atributo `sizes`; ICO multi-tamanho suportado | [EV] https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link |
| Conjunto px do favicon | MDN não manda px fixo (recomenda tamanhos por contexto; 180 touch é exemplo Apple) | [NV] px exatos por plataforma — conjunto 16/32/48+180+192/512 é alvo do projeto (§8.4) |
| Diagramas | SVG mestre; PNG ~2400 px dark/light | projeto (§10) |

Atualizar OG exige URL nova (cache por URL) [EV] Meta acima.

## 5. Caminho de produção

1. OG: composição 1200×630 de 183+002 (Krita); exportar JPG ≤8 MB (alvo <300 KB web).
2. Ícones: exportar de 002 (512² → derivados); montar `.ico` multi-resolução.
3. Diagramas: autoria SVG (Inkscape/código), exportar PNG claro/escuro; texto nunca rasterizado por IA.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; diagrama com fonte externa só CC0/BY com crédito.
Snapshot datado das docs Meta/MDN em `docs/evidencias/`.

## 7. Acessibilidade e localização

- `og:image:alt` + alt nos diagramas (`<title>`/aria-label); diagramas nunca só-cor (rótulos + formas).
- Favicon monocromático legível em tema claro/escuro da aba.
- PT-BR nos textos; diagramas com legenda textual equivalente fora da imagem.

## 8. QA — critérios de aceitação (checáveis)

- [ ] OG 1200×630 ≤8 MB; debug de compartilhamento (Meta Sharing Debugger) sem erro.
- [ ] `.ico` abre em 16/32/48; touch 180 e manifest 192/512 servem 200.
- [ ] Diagramas SVG válidos; PNG dark/light legíveis sem zoom excessivo.
- [ ] Nenhum link p/ `icon.svg` do Godot permanece.

## 9. Riscos, alternativas e pendências [NV]

- Px exatos por plataforma/serviço: [NV] (MDN não normatiza conjunto fixo) — revalidar por navegador.
- Cache de OG antigo: versionar nome do arquivo a cada troca.
- Site ainda não publicado: pacote pronto em `docs/masters/`, publicar com 250/254.
