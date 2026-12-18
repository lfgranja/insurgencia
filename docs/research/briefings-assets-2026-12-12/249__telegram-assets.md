# 249 — Telegram: foto do canal/grupo e mídia de posts

| Campo | Valor |
|---|---|
| ID / arquivo | 249__telegram-assets |
| Asset (pt-BR) | Foto de perfil do canal/grupo e imagens de posts/anúncios |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 |
| Depende de | 002 (logo), 183 (key art), 220 (capturas), 240 (masters) |
| Bloqueia | 251 (posts de liga), 254 |
| Impacto no jogador | identidade (canal de anúncios FOSS) |
| Esforço estimado | S — derivados de 240 |
| Estado no repo hoje | ausente; canal = [NV] |

## 1. Objetivo e papel no jogo

Canal/grupo de anúncios (releases, devlog curto, ligas). Foto quadrada identifica o
canal em listas; posts usam key art/capturas de 220.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** símbolo de 002 na foto; key art de 183/captura real de 220 nos posts.
- **EXCLUDES:** foto com texto miúdo (some no círculo da lista); sticker-pack por IA
  com marca alheia; mídia com dado pessoal/pessoa real sem cessão.

## 3. Entregáveis (lista fechada)

1. `telegram-foto-800x800.png` — foto de perfil quadrada do canal/grupo (entrega 800²; máx. suportado 1080² p/ vídeo animado — ver §4).
2. `telegram-post-modelo-1280.png` — imagem-modelo de post (key art + título vetorial) e `telegram-post-sem-texto.png` (mesma arte sem texto).
3. `telegram-sticker-pack/` (opcional P2): stickers originais raster a partir de ícones 010–024 — só com revisão de licença própria.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Foto estática | tamanhos gerados no servidor: 100/160/320/800/1280/2560 (faixas s/m/x/y/w/a/b); upload recomendado 800×800 | [EV] https://core.telegram.org/api/files |
| Foto animada (vídeo) | quadrado MPEG4 até 1080×1080; 800×800 recomendado | [EV] mesma URL |
| Mínimo/máximo de upload da foto | doc de files não publica mínimo de envio | [NV] — entregar 800² e revalidar no app/painel |
| Dimensão de imagem de post | não normatizada nessa doc | [NV] — entregar ≥1280² do projeto |

## 5. Caminho de produção

1. Foto: símbolo de 240 centrado com margem p/ corte circular; variante animada = loop curto de captura de 220–239 (quadrado, sem texto em IA).
2. Posts: composição Krita/Inkscape sobre 183/220; texto também na legenda do post (nunca só na imagem).
3. Stickers: rasterizar originais de 010–024, revisão jurídica própria (nada de pacote de terceiro sem licença por item).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; stickers só originais/propriamente licenciados.
Snapshot datado de https://core.telegram.org/api/files em `docs/evidencias/`.

## 7. Acessibilidade e localização

- Texto essencial sempre na legenda (leitores de tela/usuários com imagem desligada).
- Foto legível a 32–48 px (símbolo por forma, não só cor).
- PT-BR nas legendas; glossário MOBA na 1ª ocorrência do post fixado.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Foto 800×800, centro de massa dentro do círculo seguro; variante animada ≤1080² MPEG4 se usada.
- [ ] Post-modelo confere em mobile (texto não cortado pela legenda).
- [ ] Nenhum sticker com marca/licença duvidosa no pacote.

## 9. Riscos, alternativas e pendências [NV]

- Mínimos de upload e limites de mídia de post: [NV] app/painel (doc de files cobre derivados do servidor, não o upload).
- Sem canal aberto: pacote pronto em `docs/masters/`.
- Foto animada pode distrair quem tem sensibilidade a movimento: manter estática como padrão; animada só após teste de reduzir-movimento.
