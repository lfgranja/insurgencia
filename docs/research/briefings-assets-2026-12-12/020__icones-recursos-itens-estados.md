# 020 — Ícones de recursos, itens e estados

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.2 e GDD §9.3/§11.5. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 020__icones-recursos-itens-estados |
| Asset (pt-BR) | Ícones de recursos/status, itens tier 1–3 e estados de ilha/efeitos |
| Categoria | ui (ícones) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 001 (direção), 019 (folha de estilo de traço herdada) |
| Bloqueia (IDs) | 017 (linhas de recurso), 021 (marcadores), 023 (atlas) |
| Impacto no jogador | legibilidade de gameplay (economia, inventário e estado da ilha se leem sem abrir painel) |
| Esforço estimado | M — ~30 glifos simples; estados de ilha (8) exigem sistema de forma, não desenho livre |
| Estado no repo hoje | ausente — recursos são texto corrido; estados de ilha não têm visual **[EV local]** |

## 1. Objetivo e papel no jogo

Três famílias de glifos com o mesmo traço do 019: **recursos/status** (`Ouro`, `Materiais`, `Suprimentos`, `Fôlego`, `XP`, `PV`, tempo, equipe — GDD §9.3/§11, painel 017), **itens tier 1–3** (`Bandagem de Lona`, `Alavanca-item`, `Ração`, `Capacete de Milícia`, `Bigorna Portátil` — Oficina de Campo, GDD §11.5/síntese §7.2 com pipas de tier e cadeado fora da Comuna) e **estados** (ilha: Latente, Preparado, Ativo, Contestado, Convertido, Reconvertido, bloqueada, Ilha Central; efeitos: sincronia pendente/pronta/falha, silêncio, gás, escudo). Sem eles, o jogador lê números sem saber de quê, e o estado da ilha só existe em texto de debug. Fallback greybox: etiqueta de texto (Noto 010) no lugar de cada glifo.

## 2. Direção (visual/sonora/de conteúdo)

- Mesma folha do 019 (SVG 512², traço único, 1–2 cores, sem texto). Recursos = objeto material (ficha de ouro, tábuas/toras, saco de suprimentos, pulso de fôlego — **≠ coração de Vida**, síntese §7.2).
- Itens: silhueta do objeto + pips de tier (1–3 triângulos) no canto; cadeado sobreposto quando indisponível fora da Comuna (forma, não cor).
- Estados de ilha: **sistema fechado de 8 formas** (ver tabela §3) — cada estado combina contorno (tracejado/cheio/duplo) + núcleo (forma-base), para funcionar em daltonismo e a 16 px no minimapa (021).
- LOCKS: Fôlego (pulso) nunca igual a PV (coração/barra); estado nunca só por cor; pip de tier sempre no mesmo canto.
- EXCLUDES: moeda de fantasia com brilho, coração vermelho de "vida mágica", texto/letra dentro do glifo, símbolo religioso.

## 3. Entregáveis (lista fechada)

Recursos/status (8): `Ouro`, `Materiais`, `Suprimentos`, `Fôlego`, `XP`, `PV`, `tempo`, `equipe`.
Itens tier 1–3 (5 + sistema): `Bandagem de Lona`, `Alavanca-item`, `Ração`, `Capacete de Milícia`, `Bigorna Portátil` (cada um em PNG 256²; variantes de cadeado e pipas são sobreposições do 013, não arquivos novos).
Estados de ilha (8): `Latente` (contorno tracejado, núcleo vazio), `Preparado` (tracejado + ponto central), `Ativo` (cheio, núcleo em cunha), `Contestado` (cheio + corte diagonal), `Convertido` (contorno duplo preenchido), `Reconvertido` (duplo + seta de retorno desenhada), `Bloqueada` (cheio + cadeado), `Ilha Central` (duplo + estrela de 3 pontes — forma de ilha, ver 021).
Efeitos (6): `sincronia-pendente`, `sincronia-pronta`, `sincronia-falha/gás`, `silêncio`, `escudo`, `canalização-chip` (causa de interrupção do 016: dano/soltura/distância — 3 variantes).

Total: 8 + 5 + 8 + 6+3 = **30 glifos** nominais; cada um SVG mestre + PNG 128² (recurso/estado) ou 256² (item), ledger próprio.

### Estados / foco / alvos

- Os glifos são informativos; estado/alvo/foco pertencem aos componentes donos (017 linhas não focáveis; grades de loja 207+ focáveis com estes ícones a ≥44 lógicos).
- Sobreposições obrigatórias do sistema: pip de tier (canto sup. direito), cadeado (sobreposto, canto inf. direito), corte diagonal (Contestado) — nenhuma depende de cor (024).

Candidatos interinos (só com página conferida viram arquivo — regra do 019):
- `shield` (sbed, CC BY 3.0) **[EV via busca]** — https://game-icons.net/1x1/sbed/shield.html — candidato a `escudo` (rever página+24 px).
- Cadeado/setas/relógio/equipe: chrome Lucide ISC **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE (registrar nome do ícone Lucide usado por glifo).
- Demais recursos/itens/estados: candidatos **[NV]** (slug não confirmado na página do ícone).

## 4. Especificações técnicas

- Mestres SVG 512² com margem de 32 px e traço ≥14 px (folha herdada do 019); PNG RGBA 128² recursos/estados/efeitos, 256² itens (síntese §7.2) via `ImageNode` `bevy_ui` 0.20.1 **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
- Legível a 24 px (recurso em linha do 017) e estados de ilha legíveis a 16 px (minimapa do 021) — teste de redução obrigatório por glifo.
- Runtime sem SVG (síntese §0.3); atlas final é do 023 — aqui PNGs individuais (o atlas empacota depois).
- Contraste de traço ≥3:1 sobre painel (WCAG 1.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ).

## 5. Caminho de produção

1. Herdar a folha de estilo do 019 (glifo nº 5 aprovado) e desenhar recursos/itens em Inkscape.
2. Sistema de estados de ilha: desenhar **uma** forma-base e derivar os 8 por contorno/núcleo (não 8 desenhos livres).
3. Interinos: só `shield` conferido + chrome Lucide nomeado; o resto nasce original (mais barato que curadoria de 30 slugs **[NV]**).
4. Exportar, grade de contato 16/24/32 px, teste cego com os estados (sem a legenda do 021, o estado precisa ser nomeável pela forma).

## 6. Licença e proveniência (ação obrigatória)

- Originais com cessão FOSS; interino `shield` CC BY 3.0 por ícone **[EV]** — https://game-icons.net/about.html + página do ícone; chrome Lucide ISC (com subconjunto Feather MIT declarado) **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE .
- Manifesto por glifo com `estado=interino|final`; crédito BY preservado enquanto qualquer interino estiver no pacote.
- **[NV]** slugs restantes de game-icons.net e exceções CC0 por ícone — não presumir.

## 7. Acessibilidade e localização

- Forma + rótulo sempre: recurso tem nome ao lado (017), estado de ilha tem legenda (021), item tem tooltip com nome/custo (013) — XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ; WCAG 1.4.1/1.1.1 **[EV]** — https://www.w3.org/TR/WCAG22/ .
- Fôlego≠Vida por forma (pulso × coração) protege quem confunde os dois sistemas (GDD §10.1 reserva física × PV).
- Escala 200%: glifos acompanham o texto (XAG 101 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ), pipas/cadeado escalam junto sem sair do canto.
- pt-BR nos nomes (lista fechada acima); nenhum glifo usa letra — `XP/PV` são texto vivo do componente, não desenho.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 30 glifos nominais com mestre+PNG+ledger; sistema de 8 estados derivado de 1 forma-base verificável.
- [ ] Teste cego de estados: sem legenda, ≥7/8 estados nomeados corretamente a 16 px (registrar).
- [ ] Fôlego × PV e ganho × gasto (017) distinguíveis por forma em captura lado a lado.
- [ ] Itens com pipas de tier e cadeado conferidos em 32/64 px de grade de Oficina.
- [ ] Nenhum interino sem página conferida; crédito BY do `shield` (se usado) na lista de créditos.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Slugs/itens da curadoria game-icons para recursos (ex.: fichas, sacos) — mitigação: desenhar original (custo baixo, §5.3).
- **[NV]** `shield` como escudo-piquete: escudo genérico pode ler "medieval" (EXCLUDE) — se a leitura de 24 px disser medieval, redesenhar tábuas+alça (o brief já manda esse desenho).
- Risco: 8 estados virarem sopa de contornos a 16 px — mitigação: núcleo por estado (§3) + legenda do 021; se o teste cego reprovar, simplificar pares (Ativo×Contestado) com o GDD, não com remendo visual.
- Alternativa recusada: 1 ícone de recurso genérico tingido por cor (daltonismo + confusão Ouro/Materiais).
