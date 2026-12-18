# 019 — Ícones das 24 habilidades (Q/W/E/R × 6 funções)

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.2 e GDD §10 (24 habilidades nomeadas). **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 019__icones-habilidades-24 |
| Asset (pt-BR) | Conjunto de ícones das 24 habilidades das 6 funções |
| Categoria | ui (ícones) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 001 (direção de arte), 003 (manifesto/QA) |
| Bloqueia (IDs) | 014 (slots), 023 (atlas) |
| Impacto no jogador | legibilidade de gameplay (a habilidade se reconhece em 24 px antes de ler o nome) |
| Esforço estimado | L — 24 glifos originais em vetor + teste de leitura a 16/24 px; interinos reduzem para M na fase greybox |
| Estado no repo hoje | ausente — nenhum ícone de habilidade no cliente **[EV local]** |

## 1. Objetivo e papel no jogo

Um glifo por habilidade (GDD §10), usado nos slots Q/W/E/R (014), em dicas/tooltips (013), no mapa e em eventos de legenda (022). Cada ícone é desenhado do **objeto material** da habilidade (megafone, barricada, enxada…), nunca de efeito fantástico (Pilar II: nenhuma habilidade conjura energia). Sem o conjunto, o slot mostra só a letra da tecla e o jogador decora posições em vez de ler ações. Interino permitido: curadoria Game-Icons.net CC BY 3.0 por ícone (síntese §7.2) substituída pelo original glifo a glifo; o destino final é o conjunto original (24 + itens + estados).

## 2. Direção (visual/sonora/de conteúdo)

- Mestre SVG 512², silhueta em 1–2 cores (traço grosso ≥14 px no mestre para sobreviver a 24 px), legível a 24 px e testado a 16 px; fundo transparente; **sem texto, sem número, sem letras** dentro do glifo (o `N/3`, `%`, tecla são texto vivo de outros IDs).
- Família de traço única entre os 24: mesma espessura, mesmos cantos, mesma lógica de preenchimento. Cor é papel neutro (tinta única sobre painel); cor de função, se entrar, é faixa separada (024), nunca recolor do desenho inteiro.
- LOCKS: objeto material identificável sem o nome ao lado (teste cego §8); gesto humano mínimo (mão/boneco só quando a ação é o conteúdo); nenhuma aura, faísca portal ou arma de fantasia medieval/sci-fi.
- EXCLUDES: texto em IA/letreiro, referência a artista vivo, marca real, estereótipo étnico/religioso/de gênero (GDD §13.5), símbolo religioso como "efeito" (cruzes sagradas etc. — cruzar ferramentas, não símbolos).

## 3. Entregáveis (lista fechada)

Por glifo (24×): fonte SVG em `assets/ui-src/`, PNG RGBA 256 px (slot) + PNG 128 px (dica/mapa), ledger de proveniência (original ou interino com autor+URL).

### Brief por glifo — as 24 habilidades do GDD §10

| # | Função | Slot | Habilidade (GDD §10) | Brief do glifo (objeto material) | Candidato interino verificado / [NV] |
|---|---|---|---|---|---|
| 1 | Intelectual | Q | Discurso Inspirador | megafone + punho erguido pequeno ao lado (voz coletiva, não herói) | **megaphone** — Delapouite, página conferida **[EV]** https://game-icons.net/1x1/delapouite/megaphone.html |
| 2 | Intelectual | W | Propaganda | pilha de panfletos Folha A4 lançados em leque | candidato **[NV]** (slug não confirmado na página) |
| 3 | Intelectual | E | Análise Materialista | lupa sobre engrenagem trincada | candidato **[NV]** |
| 4 | Intelectual | R | Plano Mestre | prancheta com mapa de ilhas ligado por corda | candidato **[NV]** |
| 5 | Artesão | Q | Construir Barricada | barricada de tábuas com arame | **barricade** — Delapouite CC BY 3.0 **[EV]** https://game-icons.net/1x1/delapouite/barricade.html |
| 6 | Artesão | W | Oficina de Campo | bancada com toldo e caixote | candidato **[NV]** |
| 7 | Artesão | E | Armadilha Improvisada | armadilha de mandíbulas + prato, sem sangue | candidato **[NV]** |
| 8 | Artesão | R | Sabotagem Estrutural | chave inglesa + engrenagem trincada | **gear-hammer** — Lorc CC BY 3.0 **[EV via busca]** https://game-icons.net/1x1/lorc/gear-hammer.html (rever a página do ícone antes do uso) |
| 9 | Agitador | Q | Ato de Vandalismo | punho fechado em soco curto (sem impacto mágico) | **fist** — Skoll CC BY 3.0 **[EV]** https://game-icons.net/1x1/skoll/fist.html |
| 10 | Agitador | W | Fuga pelas Sombras | silhueta correndo atrás de quina de parede (tracejado) | candidato **[NV]** |
| 11 | Agitador | E | Espalhar Rumores | dois balões de fala se cruzando | **talk** — Skoll CC BY 3.0 **[EV]** https://game-icons.net/1x1/skoll/talk.html |
| 12 | Agitador | R | Greve Geral | multidão + faixa branca em branco (sem texto) | candidato **[NV]** |
| 13 | Camponês | Q | Coleta Eficiente | cesto com seta para cima (seta como forma, desenhada) | candidato **[NV]** |
| 14 | Camponês | W | Ferramentas Agrícolas | enxada ao ombro (lâmina visível) | candidato **[NV]** |
| 15 | Camponês | E | Resiliência | broto com terra e gota | candidato **[NV]** |
| 16 | Camponês | R | A Revolta | fileira de 3 figuras simples + estandarte | candidato **[NV]** |
| 17 | Guerreiro | Q | Ataque Forte | punho com impacto seco (linhas de impacto materiais) | **[NV]** reuso de `fist` com impacto é adaptação — confirmar licença/página antes |
| 18 | Guerreiro | W | Escudo de Milícia | escudo retangular de tábuas com alça (não medieval) | **shield** — sbed CC BY 3.0 **[EV via busca]** https://game-icons.net/1x1/sbed/shield.html (rever a página do ícone antes do uso) |
| 19 | Guerreiro | E | Carga de Piquete | 3 chevrons horizontais de avanço | candidato **[NV]** (chevrons também existem no Lucide ISC — ver §5) |
| 20 | Guerreiro | R | Linha de Defesa | fileira de escudos lado a lado | candidato **[NV]** |
| 21 | Aliança Mercantil | Q | Escambo | dois itens trocando em ciclo (setas circulares materiais) | candidato **[NV]** |
| 22 | Aliança Mercantil | W | Estabelecer Rotas Comerciais | rota pontilhada entre duas ilhotas ligadas por ponte | candidato **[NV]** |
| 23 | Aliança Mercantil | E | Monopólio Local | tenda/loja com cadeado | candidato **[NV]** (cadeado Lucide ISC como fallback de chrome) |
| 24 | Aliança Mercantil | R | Boicote Geral | rota riscada com X de tábuas (sem símbolo religioso) | candidato **[NV]** |

Regra de leitura da tabela: **só** o que está marcado **[EV]** com URL da página do ícone específico pode ser baixado como interino neste ID. Todo **[NV]** é hipótese de trabalho para a curadoria — slug não confirmado na página do ícone **não** vira arquivo.

### Estados / foco / alvos (do uso, não do glifo)

- O glifo em si não muda por estado: recarga/sem-Fôlego/silêncio são leituras do slot 014 (véu, dessatura, cadeado sobrepostos).
- Foco/alvo: o glifo nunca é o alvo; quem recebe foco é o slot/botão dono (013/014, ≥44 lógicos).
- Exceção de postura: Ferramentas Agrícolas (W do Camponês) tem **2 variantes** (enxada / familiaridade com o terreno = pegadas em lama) — conta como 1 glifo + 1 variante no ledger.

## 4. Especificações técnicas

- Mestre SVG 512×512, grade com margem segura de 32 px, traço mínimo 14 px, 1–2 cores, alfa limpo; export PNG transparente 256² e 128² (síntese §7.2). Runtime Bevy 0.20.1 sem loader SVG — PNG via `ImageNode`/`texture_atlas` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
- Teste de leitura obrigatório: reduzir a 24 px e a 16 px sobre fundo claro e escuro; silhueta que some a 24 px é refeita (skill `create-game-assets`: julgar na escala do jogo).
- Contraste do traço contra o painel do slot ≥3:1 (WCAG 1.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ); modo alto contraste (024) troca a tinta, não o desenho.
- Nomes de arquivo estáveis ASCII: `hab-int-q`, `hab-art-w`, … (função 3 letras + slot), versionados no manifesto; o nome interno da habilidade no sim nunca aparece no arquivo de imagem.

## 5. Caminho de produção

1. **Interino (greybox evolutivo):** baixar só os 5 **[EV]** confirmados (megaphone, barricade, gear-hammer, fist/talk, shield) com crédito por ícone no manifesto; verificar cada página do ícone na hora do download (licença CC BY 3.0 por autor **[EV]** — https://game-icons.net/about.html : "credit the original author … 'Icons made by {author}. Available on https://game-icons.net'").
2. **Curadoria do restante:** para cada **[NV]** da tabela, abrir a página real do ícone no game-icons.net, confirmar autor/licença/slug e só então baixar — ou substituir por Lucide ISC para chrome simples (cadeado, setas, chevrons **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE ) registrando que Lucide serve a chrome de UI, **não** aos slots como sistema (síntese §7.2).
3. **Final:** desenhar os 24 originais em Inkscape a partir dos briefs da tabela (objeto material), reutilizando os interinos só como referência de leitura — nunca traçar por cima de arquivo CC BY como se fosse original sem registrar derivação (CC BY permite derivar **com** crédito; o manifesto decide caso a caso: ou mantém crédito BY, ou desenha limpo).
4. Exportar PNGs, montar grade de contato 24/16 px, teste cego (§8).

## 6. Licença e proveniência (ação obrigatória)

- Game-Icons.net: **CC BY 3.0 por ícone e por autor** **[EV]** — https://game-icons.net/about.html + páginas individuais (Delapouite/Skoll/Lorc/sbed **[EV]** — URLs da tabela). Crédito devido por ícone usado, na tela de créditos e no manifesto (síntese §7.2: atribuição por ícone).
- Lucide: **ISC** no repositório oficial **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE (ícones derivados de Feather são MIT, declarados no mesmo arquivo **[EV]**).
- Manifesto por arquivo: autor, URL da página do ícone (interino) situação, hash, `licenca_spdx` (`CC-BY-3.0` interino; original com cessão FOSS no final). Exceções CC0 dentro do game-icons.net: **[NV]** por ícone — nunca presumir CC0 a partir do conjunto.
- QQAL/BY-SA/NC/ND: fora do pacote (síntese §0.4) — ícone com qualquer dessas licenças não entra nem como interino.

## 7. Acessibilidade e localização

- Nenhum glifo carrega texto (WCAG 1.4.5 **[EV]** — https://www.w3.org/TR/WCAG22/ ); o nome pt-BR/de cada habilidade é texto vivo do slot/tooltip (014/013) com nome acessível equivalente (WCAG 1.1.1 **[EV]** — mesma URL).
- Daltonismo: os 24 se distinguem por **forma/objeto**, não por cor de função (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- Glifos de 24 px seguem tamanhos mínimos de ícone do XAG 101 (glifo escala com o texto até 200% **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ).
- Sem estereótipo: nenhum glifo associa função a etnia/gênero/religião (GDD §13.5); mãos/bonecos são genéricos ou omitidos.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 24 glifos (+1 variante de postura) com SVG mestre, PNGs 256/128 e linha de manifesto cada.
- [ ] Teste cego: pessoa sem o nome ao lado acerta ≥20/24 objetos a 24 px (registrar placar; erro em par Q/R da mesma função é aceitável se o slot tiver a letra — registrar exceção).
- [ ] Grade de contato 16/24/32 px revisada sobre fundo claro/escuro; alfa real nos 72 arquivos.
- [ ] Todo interino com página do ícone conferida no ato do download (URL+autor no manifesto); todo **[NV]** ou virou **[EV]** ou saiu da lista.
- [ ] Créditos CC BY 3.0 por ícone interino presentes na tela de créditos (207+ consome a lista).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Slugs/candidatos de 18 dos 24 glifos (tabela) — curadoria página a página é trabalho deste ID, não premissa.
- **[NV]** Qualidade/leggibilidade de `gear-hammer` e `shield` como interinos até rever as páginas e renderizar a 24 px **[EV via busca]** — tratar como candidatos fortes, não como aprovados.
- Risco: interino CC BY "colar" no produto e o original nunca sair — mitigação: data de troca no manifesto (`estado=interino`, nunca `final`).
- Risco: deriva de traço entre glifos desenhados em sessões diferentes — mitigação: folha de estilo (espessura/canto/margem) aprovada no glifo nº 5 (barricada) antes dos demais.
