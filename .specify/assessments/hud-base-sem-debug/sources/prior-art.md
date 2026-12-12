# Source axis: prior-art (substrato de evidência — não é decisão)

Subagente de research, somente leitura. Web acessada em 2026-12-11.
`[EV]` verificado no registro/código citado · `[NV]` não verificado ·
`[INF]` síntese.

## 1. Interno: 070 falhou como HUD, 071 parcial

**Baseline pré-070 `[EV · high]`:** uma entidade `Text`, 36 linhas de
ticks/pixels/limites/hash; PNJs/nós/alavancas/ponto/barreiras/pontes/
armadilhas tinham estado no sim mas nenhuma mesh/marcador; sem minimapa,
prompt por alcance, direção/distância ou gauges
(`capacidades-reais.md` A7–A17/C1–C8; `research.md` C1–C3).

**070 entregou `[EV · high]`:** marcadores 3D procedurais + texto
reorganizado `[Estado]/[Progresso]/[Debug]`, objetivo/prompt, `barra_texto`
ASCII na lib pura (`specs/070…/spec.md` FR-070-1..4; `converge.md`).

**070 refutada no registro do operador `[EV · high]`:**
`hud-grafica/decision.md`: "entregou um monte de texto, ZERO HUD"; problema
provado = "nenhum widget gráfico (painel com fundo, barras desenhadas,
medidor central, barra sobre avatar, mapa)". Captura também mostrou defeito
de ordenação `[Debug]`, PNJs fora do enquadramento, ordem final/captura
antes `[NV]` por venue (`validations/hud-indicadores-visuais/evidence.md`).
`[INF · high]` Reorganizar texto + marcadores sozinhos ≠ HUD jogável neste
registro.

**071 entregou em código `[EV · high]`:** painel de recursos (barras `%`
Vida/Fôlego + Materiais/Suprimentos + presença na ilha), medidor de
sincronia (3 pips + barra + contador), barra de canalização sobre o avatar,
mapa de rotas `M`, debug `F1`; lib pura `fracao/contar_presentes/
montar_blocos_hud` + testes (`specs/071…/spec.md`;
`crates/cliente/src/main.rs:691-1053,2403-2813`; `lib.rs:369-408`).

**071 não provada visualmente `[EV · high / NV]`:** medidor/canal/mapa são
ocultos em idle por desenho → visuais aberto/ativo `[NV]`
(`validations/hud-grafica/evidence.md` linhas 4–6;
`ciclo-071-hud/README.md`); `depois.png` versionado precede fixes de ACR →
layout final `[NV]`. Captura antes é 3D-only headless vs depois screenshot
de UI → assimetria declarada. Um overlap (painel de recursos sob o texto)
já ocorreu e foi movido (`071/converge.md`) `[EV]`.

## 2. Padrão mínimo externo provado

Padrão nomeado `[INF · medium-high, das claims abaixo]`: minimapa/timers de
objetivo persistentes + barras/console do herói próprio + frames de aliados
+ cast/channel bar visível-ao-agir + prompt contextual; debug/números
separados.

- **Minimapa como superfície de objetivo, escalável:** Riot oficial,
  notas do Patch 25.17 (2026-08-26/2025-08-26 conforme registro): sem
  timers, saber do Dragão era só vendo-o/tropeçando no pit vazio; shipped
  timers de minimapa (Basic/Advanced/TAB), "keep default minimap clean and
  readable" — https://www.leagueoflegends.com/en-us/news/game-updates/patch-25-17-notes ·
  Valve oficial Dota 7.00 HUD EN/PT: minimapa de leitura rápida
  simplificado, "Scale the minimap to a size of your liking", top bar
  reduzida para visão do terreno — https://www.dota2.com/700/hud `[EV · high, 2 publishers]`
- **Frames de time + console do herói:** LoL Wiki Settings (editado
  2026-11-27): team frames mostram ícone/vida/recurso/timer de morte/
  disponibilidade de ult; sliders percentuais HUD/Minimap Scale —
  https://wiki.leagueoflegends.com/en-us/Settings · Valve HUD: ALT na
  top-bar vida/mana/buyback + targeting por retrato — mesma URL Valve
  `[EV · high]`
- **Cast/channel bar ao agir:** LoL Wiki Channel: barra de vida mostra
  "Channeling" + barra HUD com nome da habilidade/tempo restante —
  https://wiki.leagueoflegends.com/en-us/Channel · Dota Liquipedia
  Channeling (acesso por busca; fetch direto 403 `[NV]`): "time remaining
  bar will appear…how much time is left" —
  https://liquipedia.net/dota2/Channeling `[EV · medium]`
- **Falha de números na tela:** slides GDC 2013 Monolith *Guardians*:
  números always-on de ataque/regen "always looked pretty bad", movidos
  para trás de cliques; núcleo MOBA = "see state of battlefield and form
  tactical decisions" —
  https://media.gdcvault.com/gdc2013/slides/822980Evan_Lewis_GuardiansofMiddle.pdf ·
  citação Riot acima `[EV · high]`

## 3. Never-do da prior art

- **Nunca esconder informação decisória viva em log/menu:** Riot moveu
  timers para minimapa/TAB para coordenação `[EV]`; Monolith trocou
  minimapa-no-pause por preview de loadout mais rápido para acelerar
  acesso `[EV]`. Paralelo interno `[INF · medium]`: widgets 071 ocultos em
  idle não têm legibilidade em jogo provada pela captura idle.
- **Nunca cor-sozinha:** W3C WCAG 2.2 SC 1.4.1: cor não é o único meio;
  somar forma/texto; verde-válido/vermelho-inválido precisa de indicador
  extra — https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ·
  MDN Use of color: alerta "semáforo" vermelho/verde —
  https://developer.mozilla.org/en-US/docs/Web/Accessibility/Guides/Understanding_WCAG/Perceivable/Use_of_color `[EV · high]`.
  GDD §12 local já exige contraste ≥4.5:1 + cor+número+forma `[EV]`.
- **Nunca fragilidade só-tamanho-fixo:** scaling percentual HUD/minimapa
  do LoL `[EV acima]` + scaling de minimapa da Valve `[EV acima]`; W3C SC
  1.4.4 (resize 200%, sem perda) e SC 1.4.10 (reflow; exceção 2D para
  mapas/jogos, texto interno ainda não se perde) —
  https://www.w3.org/WAI/WCAG22/Understanding/resize-text.html ,
  …/reflow.html `[EV · high]`. Bevy 0.20.1: `Percent` = % do pai/janela vs
  `Px` pixels lógicos — https://docs.rs/bevy/latest/bevy/ui/enum.Val.html
  `[EV]`. Código 071 atual usa p.ex. barras `px(210)`, medidor `px(300)`/
  mapa `px(560×400)` com centragem `Val::Px(-150/-280)` `[EV código]`;
  efeito runtime em janela pequena/minimizada `[NV]`.

## 4. Alimentação de NC-2

NC-2 original (janela normal × minimizada do operador) era `[NV]`
não-carregante no assess anterior `[EV]`. Prior art adiciona: evidência
070/071 é Xvfb/headless, assimétrica, estados interativos `[NV]`, sem
captura pareada mesmo-tamanho normal/minimizada nos registros `[EV]`.
`[INF · high]` NC-2 não é fechável pelas capturas anteriores; legibilidade/
escala em tamanho real permanece gap de evidência em aberto, separado da
existência dos widgets no código.
