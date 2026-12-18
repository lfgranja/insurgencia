# 243 — Steam: eventos, anúncios e Artwork Overrides

| Campo | Valor |
|---|---|
| ID / arquivo | 243__steam-eventos-overrides |
| Asset (pt-BR) | Capa/header de evento Steam + templates de Artwork Override |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 |
| Depende de | 002 (logo), 183 (key art), 220 (capturas), 240 (masters), 241 (cápsulas base) |
| Bloqueia | 251 (ligas/torneios usam override de evento), 254 |
| Impacto no jogador | identidade/legibilidade (comunicação de update/evento dentro do Steam) |
| Esforço estimado | S — templates reutilizáveis; valor recorrente por evento |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Assets de eventos/anúncios (página do evento, anúncios recentes, hub) e o mecanismo
oficial para pôr texto conjuntural ("Major Update") nas cápsulas: Artwork Override
temporário, que expira sozinho. É o único canal legal p/ texto de evento em cápsula.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** logo primário com nome do jogo sempre presente no override, como ponto focal; arte-base = cápsula de 241.
- **EXCLUDES (oficial):** texto fora de override (nunca na cápsula base); desconto/CTA ("Wishlist now", "Play the demo"); data de lançamento/"Available Now"; copiar arte de outro produto/DLC; override >14 dias.
- Texto de override: só descrever conteúdo novo já disponível (update/evento/DLC).

## 3. Entregáveis (lista fechada)

1. `steam-event-cover-800x450.png` — capa de evento/anúncio (requerida por evento).
2. `steam-event-header-1920x622.png` — header de evento (sugerido; ver template p/ recortes).
3. `steam-override-template/` — 1 template-mestre por formato de cápsula de 241 (Header/Main/Vertical/Library Capsule) com área de texto vazia + logo travado.
4. `steam-override-exemplo-major-update.png` — 1 exemplo preenchido (texto PT+EN) validado contra as regras.
5. `steam-eventos-cadastro.md` — registro de cada override/evento: janela, textos, idiomas, expiração.

## 4. Especificações técnicas

| Asset | Dimensão/regra [EV] |
|---|---|
| Event Cover | 800×450 (requerida) |
| Event Header | 1920 larg. × 622 alt. (sugerido; semântica = 1920×622 no template) |
| Artwork Override | máx. 14 dias; expira e reverte à cápsula base |
| Localização | texto do override localizado em pelo menos os idiomas suportados pelo jogo |

Fontes: [EV] https://partner.steamgames.com/doc/store/assets/eventassets ·
[EV] https://partner.steamgames.com/doc/store/assets/overrides ·
[EV] https://partner.steamgames.com/doc/store/assets/rules (efetivas desde 2022-09-01).
Boa prática oficial: iniciar override 5 min antes do desconto p/ e-mails de wishlist
[EV] overrides. Limite de bytes: [NV] painel.

## 5. Caminho de produção

1. Montar templates sobre cópias travadas das cápsulas de 241 (Krita, camadas separadas: arte/logo/texto).
2. Por evento: preencher texto PT, traduzir p/ idiomas do jogo, agendar ≤14 dias no painel.
3. Registrar em `steam-eventos-cadastro.md` (janela, textos, responsável, expiração).
4. In-engine: arte de fundo pode reusar frame de 220; texto sempre overlay vetorial, nunca IA.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; tradução = autoria do projeto. Snapshot datado de
overrides/rules em `docs/evidencias/` a cada campanha (regras podem mudar).

## 7. Acessibilidade e localização

- Localização obrigatória do texto de override (regra oficial, não cortesia).
- Texto do override nunca embutido só em raster sem registro: guardar string PT/EN em `steam-eventos-cadastro.md`.
- Contraste texto×arte ≥4,5:1 no menor formato (Header).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cover 800×450 e Header 1920×622 exatos.
- [ ] Override: logo focal presente; texto só sobre conteúdo novo; sem desconto/CTA/data.
- [ ] Janela ≤14 dias registrada; idiomas = idiomas do jogo.
- [ ] Nenhum texto de evento vazou para cápsula base (diff visual contra 241).
- [ ] Expiração testada/emulada no preview do painel antes da campanha.

## 9. Riscos, alternativas e pendências [NV]

- Idiomas "suportados pelo jogo" dependem da página publicada — lista final [NV] painel.
- Templates de recorte do Event Header: baixar na data de uso [NV] painel.
- Sem evento marcado, override não tem uso: manter template pronto, não publicar por publicar.
