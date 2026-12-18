# 242 — Steam: assets da biblioteca (Capsule/Hero/Logo/Header, ícones cliente)

| Campo | Valor |
|---|---|
| ID / arquivo | 242__steam-biblioteca-assets |
| Asset (pt-BR) | Assets da Biblioteca Steam + ícones de comunidade/cliente |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo), 183 (key art), 240 (masters) |
| Bloqueia | 250 (press kit usa Library Hero como fundo), 254 (publicação) |
| Impacto no jogador | identidade (imagem do jogo na biblioteca de quem comprou) |
| Esforço estimado | M — 6 arquivos, mas Hero 3840×1240 exige composição com zona segura |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Imagens dentro do cliente Steam: coleções, página de detalhes do jogo na biblioteca,
atalhos e layouts compactos. Hero+Logo fazem parallax na rolagem da página de detalhes.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** Hero = só arte, **zero palavras**; Logo = só logotipo (+logomarca opcional) em fundo transparente; Capsule/Header = logo legível, sem outra string.
- **EXCLUDES:** qualquer texto no Hero; citações/prêmios/CTA em qualquer asset de biblioteca; logo redesenhado fora de 002.
- Zona segura do Hero: 860×380 no centro — conteúdo crítico (rosto/grupo) dentro dela.

## 3. Entregáveis (lista fechada)

1. `steam-lib-capsule-600x900.png` — Library Capsule (requerida; gera 300×450).
2. `steam-lib-header-920x430.png` — Library Header (requerida; se ausente usa Header Capsule da loja).
3. `steam-lib-hero-3840x1240.png` — Library Hero (requerida, PNG; gera 1920×620).
4. `steam-lib-logo-1280.png` — Library Logo transparente (requerida) + registro da posição no preview (canto inf. esquerdo / centro-topo / centro-meio / centro-baixo).
5. `steam-shortcut-512.png` (+ `.ico` gerado) — Shortcut Icon (requerido).
6. `steam-appicon-184x184.jpg` — App Icon (requerido) + `steam-macicon.icns` [NV confirmar exigência atual no painel].

## 4. Especificações técnicas

| Asset | Dimensão/formato [EV] |
|---|---|
| Library Capsule | 600×900 |
| Library Header | 920×430 |
| Library Hero | 3840×1240 PNG, sem texto, safe area 860×380 |
| Library Logo | 1280 larg. e/ou 720 alt., PNG transparente, só logo |
| Shortcut Icon | 256×256 ou 512×512, ICO ou PNG (Valve gera .ico do PNG; alpha vira preto no App Icon) |
| App Icon | 184×184 JPG |

Fontes: [EV] https://partner.steamgames.com/doc/store/assets/libraryassets ·
[EV] https://partner.steamgames.com/doc/store/assets/community ·
visão geral https://partner.steamgames.com/doc/store/assets (tamanhos pré-ago/2024 obsoletos).
Assets de biblioteca só visíveis com página da loja publicada [EV] libraryassets.
Limite de bytes: [NV] revalidar no painel.

## 5. Caminho de produção

1. Hero: recorte/composição da key art de 183/240 no template oficial (zona segura marcada), Krita.
2. Capsule/Header: recompor de 183+002 nos formatos, sem reutilizar screenshot como arte.
3. Logo: export transparente de 002 (nunca rasterizar logotipo de screenshot).
4. Ícones: símbolo de 240 em 512²; App Icon derivado com fundo sólido (alpha→preto na geração Valve, prever no design).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11 por arquivo; cessão FOSS de 183 arquivada; símbolo/logo = autoria 002.
Snapshot datado das páginas libraryassets/community em `docs/evidencias/`.

## 7. Acessibilidade e localização

- Logotipo não traduz (só nome PT); símbolo distintivo por forma, não só cor (teste mono).
- Hero legível sem texto (acessibilidade por desenho: nada essencial depende de leitura no Hero).
- Contraste logo×hero conferido nas 4 posições de preview do painel.

## 8. QA — critérios de aceitação (checáveis)

- [ ] W×H exato por arquivo; Hero PNG 3840×1240 com conteúdo crítico dentro de 860×380.
- [ ] Hero: zero texto (inspeção em 100% + OCR manual).
- [ ] Logo: fundo transparente real (alpha ≠ quadrado), só logotipo/logomarca.
- [ ] Shortcut 512² legível a 32 px; App Icon 184² JPG conferido.
- [ ] Preview no painel: logo visível nas posições testadas sobre o Hero final.

## 9. Riscos, alternativas e pendências [NV]

- `.icns` macOS: doc community menciona envio em campo próprio — exigência/validade atual [NV] painel.
- Limites de bytes e formatos aceitos por campo: [NV] painel.
- Se loja não publicada, biblioteca não exibe assets (esperado, não é erro de QA local).
