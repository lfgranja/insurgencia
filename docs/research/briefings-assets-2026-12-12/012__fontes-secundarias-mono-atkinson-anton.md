# 012 — Fontes secundárias: Noto Sans Mono, Atkinson Hyperlegible Next e Anton

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.1 (todas marcadas P1/opcional) e GDD §12.4. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 012__fontes-secundarias-mono-atkinson-anton |
| Asset (pt-BR) | Fontes secundárias: Noto Sans Mono (tabular), Atkinson Hyperlegible Next (alta legibilidade), Anton 400 (display extremo) |
| Categoria | ui / fundação |
| Onda de criação | bloco 010–024 |
| Prioridade | P1 |
| Depende de (IDs) | 010 (método de auditoria), 001 (direção de arte) |
| Bloqueia (IDs) | 017 (Mono nos números), 022 (Atkinson no modo acessível); Anton só bloqueia telas 207–218 |
| Impacto no jogador | acessibilidade (toggle de legibilidade) + precisão numérica (números que não pulam) |
| Esforço estimado | M — três famílias, três auditorias; Anton é 1 arquivo, as outras são instanciações |
| Estado no repo hoje | ausente (nenhum dos três em `assets/fonts/`) **[EV local]** |

## 1. Objetivo e papel no jogo

Três papéis **separados e fechados**, um por família — não são "fontes reserva" genéricas:

- **Noto Sans Mono 400/700** — números tabulares (largura constante): contadores do painel de recursos (017), tempos de recarga com um ou dois dígitos (014), hash/debug e catálogo. Sem ela, `9 → 10` e `Ouro 99 → 100` deslocam o layout a cada mudança (o `Text` atual por polling já sofre isso **[EV local]**).
- **Atkinson Hyperlegible Next 400/700** — toggle "alta legibilidade": troca **toda** a fonte de corpo (substitui o Noto) para jogadores que pedem diferenciação máxima de glifos (I/l/1, O/0). Não é um quarto peso do Noto; é um modo alternativo completo.
- **Anton 400** — somente logo/tela-título e lettering de cartaz COM-1 (síntese §8.2), **nunca** HUD de partida. Se o logo (bloco 001–002) não aprovar Anton, esta família sai do escopo sem custo para o resto.

Sem este ID: HUD funciona com Noto (010) em modo único; o que se perde é o toggle acessível e a estabilidade dos números. Fallback greybox = Noto 400/700 nos três papéis (registrado como limitação no manifesto até o P1 entrar).

## 2. Direção (visual/sonora/de conteúdo)

- Mono: voz de razão de estoque — fria, alinhada, sem expressão. Dígitos sempre com a mesma largura; `,` decimal e `/` estáveis.
- Atkinson: voz neutra de documento; os glifos diferenciados são o conteúdo, não há papel estético a defender além de "some" visualmente para quem não precisa dela.
- Anton: condensada pesada de cartaz; existe para gritar em tela-título e sumir no resto do jogo.
- LOCKS: Atkinson substitui o Noto **inteiro** quando ativa (nunca mistura corpo Noto + legenda Atkinson na mesma tela); Mono nunca em texto corrido; Anton nunca menor que título de tela.
- EXCLUDES: pesos intermediários das três; itálico da Atkinson (existe no METADATA **[EV]**, mas não entra — reduzir superfície de auditoria); Anton em qualquer tela de gameplay.

## 3. Entregáveis (lista fechada)

Noto Sans Mono:
1. `assets/fonts/NotoSansMono-Regular.ttf` — 400 estático completo.
2. `assets/fonts/NotoSansMono-Bold.ttf` — 700 estático completo.

Atkinson Hyperlegible Next:
3. `assets/fonts/AtkinsonHyperlegibleNext-Regular.ttf` — 400 estático completo.
4. `assets/fonts/AtkinsonHyperlegibleNext-Bold.ttf` — 700 estático completo.

Anton:
5. `assets/fonts/Anton-Regular.ttf` — 400, arquivo estático único publicado.

Comum:
6. Um `OFL-<família>.txt` por família (3 textos), manifesto por arquivo, relatório de auditoria §4.3 das três famílias e amostras nativas (Mono: `Ouro 0/99/100 · 5,0→0,0`; Atkinson: parágrafo pt-BR; Anton: `INSURGÊNCIA`).

## 4. Especificações técnicas

### 4.1 Pesos, formato e origem primária

- **Noto Sans Mono**: publicada como variável `NotoSansMono[wdth,wght].ttf`, eixos `wght` 100–900 e `wdth` 62,5–100, OFL **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmono/METADATA.pb . Instanciar 400/700 estáticos completos (variável na 0.20.1: **[NV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ).
- **Atkinson Hyperlegible Next**: variável `[wght]` 200–800, OFL; o METADATA lista **só** `latin`, `latin-ext`, `menu` como subsets **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegiblenext/METADATA.pb . Instanciar 400/700. Decorrer daí: cobertura DE além de `latin-ext` precisa de prova na auditoria (§4.3) — **[NV]** até lá.
- **Anton**: arquivo **estático único** `Anton-Regular.ttf`, peso 400, categoria DISPLAY, OFL **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb . Não há pesos a instanciar: ou entra esse arquivo ou não entra.
- Todos: TTF completo sem subset (mesma regra dos briefings 010/011); carregamento pelo `FontLoader` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ .

### 4.2 Subsets (declarado × vendorizado)

- Mono declara `latin`, `latin-ext`, `vietnamese`, `cyrillic(-ext)`, `greek(-ext)`, `menu` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmono/METADATA.pb .
- Atkinson declara apenas `latin`, `latin-ext`, `menu` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegiblenext/METADATA.pb . Consequência prática: é a família mais sensível a subset futuro; vendorizar **completo** é ainda mais obrigatório.
- Anton declara `latin`, `latin-ext`, `vietnamese`, `menu` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb .
- Nenhum subset aplicado neste ID nos três casos.

### 4.3 Auditoria de glifos pt-BR/DE (obrigatória, por família)

Mesma bateria dos briefings 010/011, com recortes por papel:

- Mono (pesos 400/700): dígitos `0123456789`, `,`, `/`, `%`, `–`, `:` (tempos `5:0`/`05:00` se o texto final os usar) + bateria pt-BR completa `ÁÀÂÃÉÊÍÓÔÕÚÇ…` e frase `OURO 100 · TEMPO 0,5s`. Critério extra: largura constante dos dígitos (medir avanço; se variar, reprovar para o papel tabular).
- Atkinson (400/700): bateria pt-BR completa + frase de diferenciação `I l 1 · O 0 · rn m` + parágrafo real do GDD §12.3. Extra DE: `ÄÖÜßẞ` — **[NV]** até a fotografia da auditoria (subset só `latin/latin-ext` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegiblenext/METADATA.pb ).
- Anton (400): só caixa-alta de frase-teste `INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO` + `ÁÀÂÃÉÊÍÓÔÕÚÇ` maiúsculas; minúsculas não são papel dela, mas a presença deve ser registrada (se faltar minúscula acentuada, registrar "Anton restrita a caixa-alta" no manifesto).

## 5. Caminho de produção

1. Instanciar/baixar os 5 TTFs completos das fontes primárias acima; Anton é cópia direta do estático publicado.
2. Auditoria §4.3 por família com relatório; reprovação de uma família não bloqueia as outras **dentro deste ID**, mas também não entra nenhum arquivo reprovado.
3. Manifesto + OFL por família antes do `git add`.
4. Integração é de outro ID (013 define quando cada família aparece; 022 define o toggle Atkinson) — este ID entrega arquivos e provas, não código.
5. Greybox enquanto P1 não entra: Noto 400/700 nos papéis Mono/Atkinson, sem Anton (tela-título usa 010/011).

## 6. Licença e proveniência (ação obrigatória)

- OFL-1.1 nas três famílias **[EV]** — METADATA.pb de cada uma: Mono https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmono/METADATA.pb ; Atkinson https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegiblenext/METADATA.pb ; Anton https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb .
- Três snapshots datados de OFL (um por família — copyrights distintos: Noto Project Authors; Atkinson Hyperlegible Next Project Authors; Anton Project Authors, todos declarados nos respectivos METADATA.pb **[EV]**).
- Manifesto por arquivo (7 TTFs+OFLs contados no §3) com sha256/bytes/verificação; crédito das três famílias nos créditos do jogo.
- **[NV]** *Reserved Font Names* nas três — conferir nos OFLs arquivados.

## 7. Acessibilidade e localização

- Atkinson é o artefato de acessibilidade deste ID: responde ao XAG 101 ("inclua pelo menos uma opção sem serifa; fontes completas para todos os idiomas suportados" **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ) e à versão pt-BR da diretriz **[EV]** — https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display . A troca para Atkinson deve preservar tamanhos/escala 200% (WCAG 1.4.4 **[EV]** — https://www.w3.org/TR/WCAG22/ ); quem liga o toggle não pode perder o piso de 18/26 px.
- Mono tabular reduz movimento de layout (números que não pulam) — benefício cognitivo direto, alinhado ao XAG 103 (múltiplos canais **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ): número estável + rótulo + ícone.
- DE: Mono declara `de_Latn` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmono/METADATA.pb ; Atkinson/Anton em DE = **[NV]** até auditoria.
- Anton restrita a título: texto dentro de imagem/logo tem isenção de contraste nas diretrizes, mas **não** usar isso para exibir informação dentro da partida (WCAG 1.4.5 imagens de texto **[EV]** — https://www.w3.org/TR/WCAG22/ ).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 5 TTFs + 3 OFLs arquivados; manifesto e hashes completos.
- [ ] Auditoria §4.3 aprovada por família; Mono com largura de dígito constante medida e registrada.
- [ ] Atkinson: parágrafo pt-BR de referência legível nos dois pesos; troca Noto↔Atkinson sem mudar tamanhos (prova com o briefing 013).
- [ ] Anton: frase-teste em caixa-alta aprovada; nenhum uso fora de título/cartaz (revisão de uso).
- [ ] Soma dos bytes das três famílias dentro do teto de fontes (síntese §11.3) ou desvio justificado por família.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Cobertura DE da Atkinson (subsets só latin/latin-ext **[EV]**) e da Anton fora de caixa-alta — auditoria decide; reprovação parcial vira restrição registrada, não gambiarra de fallback.
- **[NV]** Variável/fallback na 0.20.1 — mitigado com estáticos.
- Risco: P1 virar P0 por dentro (toggle Atkinson puxado para o MVP) — se acontecer, este ID sobe de prioridade inteiro, não só a Atkinson.
- Alternativa recusada: fonte mono do sistema operacional — quebra a reproducibilidade do pacote e o OFL arquivado.
