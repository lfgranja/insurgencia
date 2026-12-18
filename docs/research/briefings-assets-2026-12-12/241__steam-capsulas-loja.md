# 241 — Steam: cápsulas da loja (Header/Small/Main/Vertical, fundo, screenshots)

| Campo | Valor |
|---|---|
| ID / arquivo | 241__steam-capsulas-loja |
| Asset (pt-BR) | Cápsulas Steam da página da loja + fundo + screenshots da loja |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo), 183 (key art), 188 (masters sociais), 220 (capturas), 240 (masters) |
| Bloqueia | 243 (overrides reusam estas cápsulas base), 254 (publicação Steam) |
| Impacto no jogador | identidade + legibilidade de gameplay (primeira leitura do jogo) |
| Esforço estimado | M — composições sobre 240, mas 5 formatos + ≥5 screenshots rotulados |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Imagens da página da loja Steam (carrossel, listas, busca). É a vitrine: diz em 1 s o
que é Insurgência (arquipélago, 3 rotas → Ilha Central, grupo ≥2 em tomada). Ausente ⇒
página não publica (requeridos na doc oficial).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** logotipo de 002 legível contra o fundo em todos os formatos; key art de 183;
  PG-13 em todas as cápsulas (regra geral Steamworks).
- **EXCLUDES (regra oficial):** review/premiação/desconto/CTA ("Wishlist now"),
  texto além de nome + subtítulo oficial, promoção de outro produto
  [EV] https://partner.steamgames.com/doc/store/assets/rules
- Screenshots: **só gameplay real** — proibido concept art, still cinematográfico
  pré-renderizado, prêmio ou copy de marketing embutida
  [EV] https://partner.steamgames.com/doc/store/assets/standard

## 3. Entregáveis (lista fechada)

1. `steam-header-920x430.png` — Header Capsule (requerida).
2. `steam-small-462x174.png` — Small Capsule (requerida; logo quase preenchendo, legível no menor tamanho).
3. `steam-main-1232x706.png` — Main Capsule (requerida; topo da home Steam).
4. `steam-vertical-748x896.png` — Vertical Capsule (requerida).
5. `steam-bg-1438x810.png` — Page Background (opcional).
6. `steam-screenshots/shot-01..08.png` (+ variantes localizadas PT/EN quando houver) — mínimo 5.

## 4. Especificações técnicas

| Asset | Dimensão [EV] | Obrigatório |
|---|---|---|
| Header Capsule | 920×430 | sim |
| Small Capsule | 462×174 (gera 120×45 e 184×69) | sim |
| Main Capsule | 1232×706 | sim |
| Vertical Capsule | 748×896 | sim |
| Screenshots | ≥1920×1080, 16:9, ≥5, gameplay real | sim |
| Page Background | 1438×810, sutil/não-brilhante | opcional |

Fonte de todos: [EV] https://partner.steamgames.com/doc/store/assets/standard e
visão geral https://partner.steamgames.com/doc/store/assets ("August, 2024: ...
Old dimensions are no longer accepted" — tamanhos pré-ago/2024 de blog estão obsoletos).
Limite de bytes por upload: doc não publica nesta página ⇒ [NV] revalidar no painel.
Marcar ≥4 screenshots "suitable for all ages" p/ aparecer em vitrines
[EV] página standard acima.

## 5. Caminho de produção

1. Partir de 240 (key art limpa + logo transparente de 002).
2. Compor cada formato no template oficial Valve (download na página standard) em Krita.
3. Screenshots: exportar de 220 (captura in-engine), sem overlay de texto; legendas PT/EN em `rotulos.json` (240), variantes localizadas por sufixo de idioma se exigido no painel.
4. Conferir legibilidade do logo em 120×45 (menor derivado da Small).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11 da síntese por arquivo + cessão FOSS de 183 arquivada; screenshots são
capturas do próprio cliente (autoria do projeto). Snapshot datado da página de
templates/reguas em `docs/evidencias/` na data do upload.

## 7. Acessibilidade e localização

- Screenshots localizados PT/EN (Steam aceita variante por idioma — namespace do arquivo, ex. `shot-01_en.png`; confirmar no painel [NV]).
- Logo nunca só cor: símbolo+nome legíveis em mono sobre fundo ocupando a cápsula.
- Alt-text dos screenshots fica no `rotulos.json` (240), não pixelado na imagem.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Dimensões exatas da tabela (script de raster-QA confere W×H).
- [ ] Zero texto além de nome/subtítulo; zero CTA/prêmio/desconto (revisão visual contra rules).
- [ ] Logo legível a 120×45 e 184×69.
- [ ] ≥5 screenshots ≥1920×1080, gameplay real, ≥4 marcados suitable-for-all-ages no painel.
- [ ] PG-13 em todas (sem gore/violência explícita nas cápsulas).

## 9. Riscos, alternativas e pendências [NV]

- Limite de MB/formato de arquivo aceito no upload: [NV] painel Steamworks.
- Templates Valve atualizados após ago/2024: baixar na data do upload, não reusar blog.
- 183+220 são o caminho crítico; sem eles, cápsula provisória = frame in-engine + logo (marcada provisória, não publicar).
