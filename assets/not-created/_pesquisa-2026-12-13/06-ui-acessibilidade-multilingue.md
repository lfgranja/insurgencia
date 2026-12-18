# 06 — UI/fontes/acessibilidade multilíngue (reverificação 13/12/2026)

> Subagente de pesquisa UI/FONTES/ACESSIBILIDADE MULTILÍNGUE (EN primário +
> edições ES/DE/PT-BR quando oficiais) para Insurgência (Bevy 0.20.1, UI sem
> SVG em runtime). Data de verificação ao vivo: **13/12/2026**.
> Lidos antes de pesquisar: `docs/research/2026-12-12-assets-insurgencia.md` §7
> (linhas 344–406), `assets/not-created/010-024__nao-criados-ui-fontes.md`
> (integral) e o início de `assets/not-created/200-218__nao-criados-ui-telas.md`
> (resumo executivo, critérios, método e tabela 200–218).
> Este arquivo é o **único** escrito por esta tarefa; nenhum asset/código foi
> criado/alterado. Rótulos: **[EV]** = conferido ao vivo na data/fonte citada;
> **[NV]** = não verificado — não usar como fato. “Empréstimo de WCAG” =
> critério web usado como piso de desenho para HUD Bevy, **não** alegação de
> conformidade legal WCAG de software nativo.

## 0. Método e limites (o que esta reverificação pode afirmar)

- Fontes primárias buscadas ao vivo: W3C WCAG 2.2 (Recommendation +
  *Understanding* por SC), Microsoft Learn/docs.xbox.com XAG 101–104,
  docs.rs `bevy_ui`/`bevy_ui_widgets` **0.20.1**, página Kenney *Input
  Prompts*, MDN `<link>`/metadados, ogp.me, Apple HIG *App icons* e guias
  Material (asm). Cada afirmação externa carrega URL + 13/12/2026.
- Rechecagem local barata em 13/12/2026 (grep/`ls` no checkout de trabalho,
  sem build — ver §6): `crates/sim/src/lib.rs` = 5 linhas;
  `crates/cliente/src/main.rs` = 1719 linhas; grep por
  `Slider|Checkbox|bevy_ui_widgets` em `crates/cliente/src` = 0; grep por
  telas (`TelaTitulo|Pausa|Settings|Embarque|Lobby|Replay`) = 0;
  `assets/core/ui/paineis/*veu*` = vazio. Isso confirma ausência, **não**
  prova que `origin/dev` esteja idêntico — a divergência de âncora §0.1 da
  síntese de 12/12 permanece **[NV]** até reconciliar a árvore.
- Onde o fetch direto falhou ou voltou vazio, o texto diz isso e marca
  **[NV]** — snippet de busca não vira **[EV]** de página lida.

## 1. WCAG 2.2 — os cinco SC pedidos, texto normativo e uso no HUD

Fonte-mãe **[EV 13/12/2026]**: https://www.w3.org/TR/WCAG22/ — *Web Content
Accessibility Guidelines (WCAG) 2.2*, W3C Recommendation **12 December
2024** (`/TR/2024/REC-WCAG22-20241212/`). Os *Understanding* abaixo são
documentos informativos; o texto normativo citado é o do SC no TR.

| SC | Nível | Texto normativo (resumo fiel) | Aplicação honesta a Insurgência (Bevy) |
|---|---|---|---|
| **1.4.1 Use of Color** | A | “Color is not used as the only visual means of conveying information, indicating an action, prompting a response, or distinguishing a visual element.” [EV: https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html 13/12/2026] | Estados de ilha (020/021), sincronia pendente/pronta/falha, Fôlego×PV e ganho×gasto **exigem** forma+rótulo+número além da cor; toolbar de slots sem-Fôlego não pode ser só dessaturação (014). Diferença só de matiz sem ≥3:1 de luminância **não** conta como redundância visual (nota do *Understanding* 1.4.1). |
| **1.4.3 Contrast (Minimum)** | AA | Texto e imagens de texto ≥ **4.5:1**; texto/gráfico grande ≥ **3:1**; exceções: incidental/inativo, decoração pura, logotipo. Não arredondar (4.499 falha). [EV: https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html 13/12/2026] | Piso p/ HUD, legendas (022), banners/toasts (204) e prompts com texto. “Grande” WCAG = ≥18 pt (≈24 CSS px) ou ≥14 pt bold (≈18.5 CSS px) — **não** confundir com “grande” XAG (§2), que é maior. Inativo/desabilitado é exceção WCAG, mas XAG 102 exige ≥3:1 p/ texto inativo (§2) — vale o mais exigente dos dois ao desenhar cadeado/riscado (013/017). |
| **1.4.11 Non-text Contrast** | AA | Informação visual p/ identificar componentes/estados de UI e objetos gráficos necessários à compreensão ≥ **3:1** contra cores adjacentes; exceções: inativo, apresentação determinada pelo agente, essencial. Não arredondar (2.999 falha). [EV: https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html 13/12/2026] | Bordas de painéis/botões (013), contorno de foco, marca/cursor de checkbox e polegar de slider, ícones-marcadores (021) e o anel de sincronia (015) precisam de 3:1 **contra o adjacente real** (inclusive fundo de mundo, não só `painel` — lacuna já registrada em 024). Hover só-cor sem perda de contraste do componente é o caso-limite descrito no *Understanding*; foco ≠ hover. |
| **2.4.11 Focus Not Obscured (Minimum)** | AA (novo em 2.2) | Componente que recebe foco de teclado “is not entirely hidden due to author-created content”. Parcialmente obscurecido ainda passa neste AA (o AAA 2.4.12 exige não-obscurecido); indicador totalmente coberto tende a falhar 2.4.7. [EV: https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html 13/12/2026] | Traduzir p/ gamepad/teclado: modal (pausa/settings/loja) deve tomar foco e conter o anel; banner/toast/legenda **não** pode cobrir por inteiro o item focado (204/205/209/210). É o critério que proíbe “foco por baixo do modal” e toast sticky sobre a grade focável. |
| **2.5.8 Target Size (Minimum)** | AA (novo em 2.2) | Alvo de ponteiro ≥ **24×24 CSS px**, ou exceção de espaçamento (círculo Ø24 CSS px centrado na *bounding box* sem intersectar outro alvo/círculo), equivalente, inline, controle do agente ou essencial. Slider/seletor espacial = um alvo só. [EV: https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html 13/12/2026] | Piso, **não** meta: a síntese de 12/12 já manda mirar ≥44 (Enhanced 2.5.5 = 44×44, citado no *Understanding* 2.5.8 como referência). Slot QWER ≥56 lógicos (014) passa com folga; ícone 16 px clicável e pino de minimapa denso só se salvam pela exceção *essential/spacing* — registrar a exceção, não presumir passe. Zoom do usuário não salva alvo pequeno (nota explícita do SC). |

Leitura de conjunto **[EV 13/12/2026]**: os três SC “de contraste” são
complementares e não substituíveis — 1.4.1 proíbe cor-como-único-meio,
1.4.3 cobre texto, 1.4.11 cobre gráfico/controle/estado. Um HUD que passe
só em 1.4.3 ainda reprova se estado de ilha for só cor (1.4.1) ou se a
borda/foco não tiver 3:1 (1.4.11). Nenhuma dessas verificações foi
executada no cliente em 12/12 nem nesta tarefa **[NV]** — faltam telas
montadas (§5).

## 2. Xbox Accessibility Guidelines 101–104 (EN primário; PT-BR/ES/DE oficiais)

### 2.1 EN primário — números que valem p/ o desenho

Todas **[EV 13/12/2026]** em Microsoft Learn (páginas arquivadas com aviso
“XBOX Docs are now on docs.xbox.com”, `updated_at 2026-12-02`):

- **XAG 101 Text display** — https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101
  - Tamanho mínimo **padrão na abertura**, medido por *body height*
    (ascendente + altura-x + descendente; pixel de contorno só conta se
    contraste >2:1 contra o fundo): **Console 26 px @1080p / 52 px @4K;
    PC/VR 18 px @1080p / 36 px @4K**; Mobile/Game Streaming 18/36/72 px a
    100/200/400 DPI, linear. Lupa da plataforma **não** mitiga texto pequeno.
  - Glifos: texto **dentro** do glifo obedece ao mesmo mínimo; glifo
    escala com o texto até **200%** do mínimo. (Era aqui que 12/12 resumia
    “18 px PC / 26 px TV” — segue correto; o detalhe novo é a régua de
    *body height* e a regra do contorno.)
  - Escala: jogador pode redimensionar até **200%** do mínimo sem perda de
    conteúdo/função/significado (ex.: console 1080p 26→52 px); cabeçalho
    continua distinguível; texto fora da tela ganha rolagem/pop-up/abreviação;
    **sem** rolagem nos dois eixos num elemento só; reduzir abaixo do
    mínimo por escolha do jogador é aceitável.
  - Estilo/espaçamento/caso: ≥1 opção sans-serif; alternativa não-estilizada
    se a fonte for decorativa; conjuntos completos p/ todos os idiomas
    suportados; blocos >2 linhas com espaçamento configurável ou mínimos
    (largura ≤80 glifos, entrelinha ≥1.5, parágrafo ≥2× entrelinha, letra
    ≥0.12× fonte, palavra ≥0.16× fonte); frase em *sentence case* optável;
    alinhamento esquerda/direita conforme idioma (não centro/justificado).
- **XAG 102 Contrast** — https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102
  - Padrão **4.5:1**; grande **3:1**; texto inativo **3:1**; modo alto
    contraste **≥7:1** em todos os elementos; placeholder/campo 4.5:1
    (3:1 se grande). Sobre fundo não-sólido, medir contra a **área de
    menor contraste**. “Grande” XAG (corpo): console 52 px @1080p /
    104 px @4K; PC/VR 36/72 px. Logotipo/decoração sem exigência — o resto
    do HUD, não. Recomenda ler o alto-contraste da plataforma na abertura.
  - Divergência útil vs WCAG: XAG 102 **não** isenta texto inativo como
    WCAG 1.4.3/1.4.11 — exige 3:1. Para Insurgência, o piso de desenho é o
    XAG quando for mais estrito (desabilitado, cadeado tier 2/3, slot em recarga).
- **XAG 103 Additional cues** — https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/103
  - Conteúdo crítico por ≥2 canais sensoriais; cor nunca sozinha (forma/
    padrão/ícone/texto somam); cinzar desabilitado exige segundo meio
    (símbolo/texto); simulador de daltonismo **não** substitui teste com
    jogadores daltonicos — frase literal da fonte, diretamente aplicável
    ao item 024/“teste cego em cinza”.
- **XAG 104 Subtitles/captions** — https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/104
  - Legenda = fala; caption = todo áudio importante. Identificar emissor a
    cada troca (cor só **com** texto); ligar por padrão ou antes do jogo;
    direção espacial quando não-óbvia; liga/desliga e tipos independentes;
    honrar configuração da plataforma. Forma: tamanho XAG 101 por padrão,
    escala até **200%**, **≤40 caracteres/linha, ≤2 linhas** (3 em exceção),
    quebra manual preferida, caso misto, ≥1 sans, fundo sólido configurável
    com opacidade 0–100%, não cobrir UI importante no tamanho máximo;
    **prévia** fiel do resultado. Isto valida mecanicamente o teto de 022
    (≤40×2) — e o caso DE alongado de 022 continua sem amostra (§5).

### 2.2 Edições multilíngues — existem e concordam nos números

| Edição | URL 101 conferida ao vivo 13/12/2026 | Resultado |
|---|---|---|
| EN (primária) | https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101 | **[EV]** 26/52 console, 18/36 PC/VR, 200%. |
| PT-BR | https://learn.microsoft.com/pt-br/gaming/accessibility/xbox-accessibility-guidelines/101 | **[EV]** Mesmos números (26 px 1080p/52 px 4K; 18/36 PC/VR; 200%); `updated_at 2026-12-06`. |
| ES (es-ES) | https://learn.microsoft.com/es-es/gaming/accessibility/xbox-accessibility-guidelines/101 | **[EV]** Mesmos números; `updated_at 2026-12-06`. |
| DE (de-de) | https://learn.microsoft.com/de-de/gaming/accessibility/xbox-accessibility-guidelines/101 | **[EV]** Mesmos números; `updated_at 2026-12-06`. |

Confirmação por busca **[EV 13/12/2026]**: a página DE aparece indexada
como “Xbox Barrierefreiheitsrichtlinie 101” (learn.microsoft.com/de-de/…)
com a mesma tabela. Para 102–104, esta tarefa leu EN integralmente e só
amostrou 101 nas três línguas — igualdade numérica de 102–104 em
PT-BR/ES/DE é **[NV]** (não abrir sem reler; a estrutura espelhada sugere
paridade, mas sugestão não é evidência). Implicação prática: o requisito
“fontes com conjunto completo p/ todos os idiomas” (XAG 101) + caso DE de
022 pedem auditoria de glifos pt-BR/DE por família — o `cmap` de 12/12
achou setas ↑↓←→ ausentes nos Noto (§2 de 010-024) e a inspeção visual
seguia pendente; nada disso mudou em 13/12 por esta pesquisa **[NV]**.

## 3. Bevy 0.20.1 — `bevy_ui`, `bevy_ui_widgets`, `UiScale` e safe-area

- **`bevy_ui` 0.20.1 [EV 13/12/2026]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ :
  crate ECS de UI com Flexbox/Grid, `widget::{Button, ImageNode, Text}`,
  `Node`, `Val::{Px,Percent,Em,Rem,Vw,Vh,…}`, `auto_directional_navigation`
  e reexports de estados (`Checked/Pressed/Selected/InteractionDisabled`).
  A página-índice **não** lista loader de SVG — coerente com a decisão de
  12/12 “SVG é fonte de autoria; runtime = PNG rasterizado offline”. A
  afirmação forte “0.20.1 não tem nenhum caminho SVG” é **[NV]** por
  ausência-na-índice (provar exigiria auditoria de features); a decisão de
  pipeline não depende dela.
- **`bevy_ui_widgets` 0.20.1 [EV 13/12/2026]** —
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/ : widgets
  *headless* (sem estilo) com estado **externo** — `Button` (`Activate`),
  `Checkbox`, `RadioButton/RadioGroup`, `Slider` (`SliderValue/Range` +
  `slider_self_update`), `ListBox/ListItem`, `TabList/Tab`,
  `Scrollbar/ScrollArea`, `Dialog/ModalDialog` (com *focus trap* via
  `ModalDialogBarrier`), `MenuButton/MenuItem`, `TextInput`, `popover`
  (posicionamento de tooltip/popover). Consequência de desenho: o spike
  013 não é “ligar um tema” — é implementar modelo/view por eventos
  (`ValueChange`/`Activate`) **e** pintar os 5 estados sobre os PNGs de
  013. Nenhum widget estava consumido em 12/12 (grep = 0) e segue 0 em
  13/12 no checkout rechecando (§0) **[EV local]**.
- **`UiScale` [EV 13/12/2026]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/struct.UiScale.html :
  “A multiplier to fixed-sized UI values. Note: This will only affect
  fixed UI values like `Val::Px`.” Ou seja: `UiScale` sozinho **não** é a
  escala de acessibilidade 200% (XAG 101/102, WCAG 1.4.4/1.4.10 por
  empréstimo) — texto em `Px` escala junto, mas `Percent/Em/Rem` e layout
  reagem diferente; a política de 200% precisa ser provada por captura no
  componente montado (itens BLOQUEADO de 013/017/022 em 12/12), não
  presumida da existência do recurso.
- **Safe-area [EV 13/12/2026, por ausência no core + presença em terceiros]**:
  a busca por `safe_area` em docs.rs devolve apenas crates de terceiros
  (`bevy_wings_ui_responsive`, `bevy_ios_toolkit`, `bevy_ios_safearea`) —
  nenhum tipo `SafeArea` no `bevy_ui` 0.20.1 indexado. Confirma 12/12:
  **sem safe-area API no core; inset manual**. Adotar crate de terceiros
  só após auditoria de pin/licença/manutenção **[NV]** — não é decisão
  desta pesquisa.

## 4. Kenney Input Prompts — página ao vivo (o pacote mudou depois de 12/12)

**[EV 13/12/2026]** https://kenney.nl/assets/input-prompts :

- Título *Input Prompts*, licença **CC0** (link
  creativecommons.org/publicdomain/zero/1.0/ na própria página),
  **1,500 assets, 64×64**, lançado 20 Jan 2024, **última atualização
  1.5a em 11 July 2026** (data futura em relação ao calendário civil, mas é
  o carimbo que a página exibe ao vivo — registrar como carimbo da fonte,
  não como fato cronológico).
- Conteúdo declarado: Xbox (360/One/Series), PlayStation 1–5, Steam
  Deck/Controller/Frame, Valve Index, Switch/Switch 2, Wii/WiiU/GameCube,
  Meta Quest 1–3, Playdate, teclado+mouse, gestos touch, controles
  genéricos e *flairs* (overlays). Há ainda séries irmãs *Input Prompts
  Pixel* e *Pixel 1-Bit*.

Relação com o inventário local **[EV local 12/12 + recheque de ausência
13/12]**: `assets/core/ui/prompts/kenney/` tem **41 PNG 64² curados**
(teclado 11, xbox 12, playstation 12, genérico 6) + `inventario.csv` —
subconjunto manual do pacote de 1.500, não o pacote. A curadoria continua
correta como método (só o subconjunto entra no manifesto), mas três
pendências de 018 seguem abertas e esta página **não** as resolve:
(1) exports dedicados 24/32/48 px de altura (só há 64² nativo);
(2) veredito de logotipo item a item nos prompts PlayStation;
(3) correção do fragmento que rotulava a LICENSE Kenney como MIT contra o
CC0 da página. E o remapeamento (§5) não é problema de arte de prompt:
tecla-em-branco + texto vivo já é a solução prevista — falta o cliente,
não o glifo.

## 5. Favicon/OG (MDN/OGP), Apple HIG e Material — aplicabilidade e limites

### 5.1 MDN favicon + Open Graph

- **Favicon/touch [EV 13/12/2026]** https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link :
  `<link rel="icon" href="favicon.ico">`; `rel="apple-touch-icon"` com
  `sizes` (exemplos 167/180/152/120); atributo `sizes` aceita `any`
  (vetor, ex. SVG) ou lista `WxH`; ICO multi-tamanho é o formato de melhor
  suporte cruzado quando há preocupação de compatibilidade. A antiga URL
  `/docs/Web/HTML/Guides/Favicons_and_touch_icons` retornou **404** nesta
  tarefa **[EV]** — citar a página `<link>` acima, não a URL morta.
- **OG [EV 13/12/2026]** https://ogp.me/ (protocolo): quatro
  propriedades requeridas — `og:title`, `og:type`, `og:image`, `og:url`;
  `og:image:alt` é **recomendada** (“If the page specifies an og:image it
  should specify `og:image:alt`”), junto de `og:image:width/height/type`;
  `og:locale`/`og:locale:alternate` cobrem as edições multilíngues.
  MDN (metadados) descreve o mesmo trio `og:image/description/title`
  **[EV via busca, snippet primário 13/12/2026]** —
  https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Structuring_content/Webpage_metadata .
  Para Insurgência: conjunto favicon (008) e OG 1200×630 com `og:image:alt`
  (síntese §8.4/§10) seguem a spec — produzir exige a marca/key art, que
  não é tarefa desta pesquisa **[NV]**. Nada muda na regra “sem SVG em
  runtime Bevy”: favicon SVG `any` é coisa de *site*, não do cliente.

### 5.2 Apple HIG App icons — válido, mas fora do canal atual

- **[NV fetch direto vazio 13/12/2026; EV-snippet de busca]** 
  https://developer.apple.com/design/human-interface-guidelines/app-icons
  retornou vazio via fetch; o snippet primário recuperado por busca cita
  a tabela: iOS/iPadOS/macOS **1024×1024 px** (sistema mascara em retângulo
  arredondado, gera variantes), tvOS 800×480, visionOS 1024×1024,
  watchOS 1088×1088; changelog com entradas em 2025–2026 (Liquid Glass/ícones
  em camadas). Tratar os números como **[NV]** até reler a página com
  renderização — suficiente, porém, p/ concluir o ponto de escopo:
- **Aplicabilidade:** Insurgência hoje é cliente desktop Bevy (sem canal
  iOS/macOS declarado); HIG é spec **condicional** (“se um dia houver port
  Apple, um mestre 1024² quadrado sem máscara prévia”). Não gera entregável
  P0/P1 agora, e a escada antiga de tamanhos pequenos (180/167/120…)
  **não** deve ser copiada de blog — a própria Apple gera as variantes do
  mestre único.

### 5.3 Google Material icons — referência de grade, não fonte de glifos

- **[EV 13/12/2026 via busca primária]** guias Google Fonts/Material:
  ícones recomendados em **18/24/36/48 px** (padrão 24 px; Material 3:
  grade 24 dp, área viva 20×20 dp + 2 dp de padding, tamanhos óticos
  20–48 dp, alvo 48 dp p/ símbolo de 24 dp).
  Fontes: https://developers.google.com/fonts/docs/material_icons e
  https://m3.material.io/styles/icons/designing-icons (descobertos por
  busca; fetch direto não executado nesta tarefa — **[NV]** de página
  completa, **[EV]** dos números no snippet oficial).
- **Aplicabilidade:** úteis só como régua de *design* (grade 24 + padding
  2 + área viva) p/ os glifos originais 019–021 — **não** como biblioteca
  a embarcar: Material *Icons* clássico está sem atualização (repo
  oficial o diz) e *Symbols* é fonte variável, incompatível com o
  `FontLoader` ttf/otf da decisão de 12/12 sem spike. Glifo de chrome
  avulso, se um dia entrar, passa pelo mesmo crivo de licença do §0.4 da
  síntese (ISC/MIT/Apache aceitos; o resto, fora).

## 6. O que continua faltando nas fatias 010–024 / 200–218 (conferido)

Status herdado das duas auditorias de 12/12 e rechecado onde havia grep
barato. Nada abaixo foi criado por esta pesquisa.

### 6.1 Os quatro bloqueios nomeados na tarefa

| Bloqueio | Estado em 13/12/2026 | Evidência |
|---|---|---|
| **Shader cônico de recarga (014 véu + 015 arco de sincronia)** | **Continua BLOQUEADO** — nem asset nem código. | 12/12: 0 máscaras de véu em `paineis/**`, 0 shader/wgsl/cônico em `crates/**`. Recheque 13/12: `assets/core/ui/paineis/*veu*` vazio; grep `wgsl|shader` em `crates/` só achou “avatar cônico”/“marcador cônico” (malha 3D, não shader de UI) **[EV local]**. Spike único 014×015 (shader WGSL × 36 máscaras) segue por fazer. |
| **Matriz de controles remapeáveis (018 + 210)** | **Continua BLOQUEADO** — arte de prompt existe, comportamento não. | 12/12 (018): prompts Kenney embarcados, mas dica de F ≤2 m/≤1 s, troca de dispositivo e “remapeamento sem redesenho” sem nenhum consumo em `crates/`; mapeamento de console é **[SUPOSIÇÃO]** do GDD §12.2. 210 (settings): NAO-CRIADO, sem persistência de preferências. Recheque 13/12: grep `remape` = 0 **[EV local]**. A Matriz 4 famílias × 3 afiliações de marcadores (021) também segue NAO-CRIADO (8 `marc-*` genéricos, sem bordas por afiliação) — não confundir as duas “matrizes”. |
| **Testes cegos de ícones (019/020/021/024)** | **Continua BLOQUEADO** — zero placares. | 12/12: 019 exige ≥20/24 a 24 px (fragmento declara teste cego **[NV]**); 020 exige ≥7/8 estados a 16 px sem legenda; 021 exige leitura a 24 px sem fundos claros + cinza + sem cobrir avatar; 024 exige capturas C1–C3 + cinza. XAG 103 (reconfirmado §2) veda trocar jogador daltonico por simulador. Nenhum registro novo em 13/12 **[EV: grep “teste cego” só devolve as próprias linhas de 12/12]**. |
| **Telas além da (futura) tela-título (200–218)** | **Continua 0 CRIADO** como componente/tela do próprio ID. | 12/12: 10 NAO-CRIADO (201,202,205–210,213,216), 5 BLOQUEADO (211,214,215,217,218), 4 PARCIAL só-texto (200,203,204,212). Nem a 207 tela-título existe: boot entra direto na cena. Recheque 13/12: grep de telas em `crates/cliente/src` = 0; `sim` segue placeholder de 5 linhas no checkout **[EV local]**. Ou seja: não é “só falta título” — falta a máquina de telas inteira (foco inicial, pilha modal 209/210, foco-trap 205). |

### 6.2 Demais faltas relevantes (de UI/fontes/acessibilidade) que persistem

Herdadas de 010–024 (118 linhas: 29 CRIADO-EMBARCADO, 37 PARCIAL,
31 NAO-CRIADO, 21 BLOQUEADO em 12/12) — esta tarefa não recontou o disco
inteiro; só confirma que os itens abaixo **não** foram resolvidos pela
pesquisa ao vivo:

- **Componentes 013**: slider, checkbox (6), radio (6), scrollbar (3),
  tooltip, toast, divisor e campo de texto seguem NAO-CRIADO como arte —
  embora os *widgets* correspondentes existam na 0.20.1 (§3). A grade de
  contato 24/32/44 px e os exports em 3 tamanhos seguem PARCIAL.
- **Fontes 010–012**: TTFs embarcados, mas amostras renderizadas
  (18/26/36/72 px claro+escuro), inspeção visual do desenho pt-BR/DE
  (só `cmap`; setas ausentes nos Noto) e smokes no cliente seguem
  pendentes; `main.rs` carrega só o Regular. Teto de bytes (§11.3) sem
  justificativa registrada.
- **Tokens/temas 024**: contraste medido só vs `painel` (falta vs fundo de
  mundo mais claro @1080p); hex Okabe–Ito seguem **[NV]** (primária publica
  imagens Fig.16/17 sem tabela hex — confirmado em 12/12, sem mudança
  encontrada); **C1 (protanopia) ≡ C2 (deuteranopia)** idênticos no JSON —
  a verificar se a igualdade foi corrigida (não rechecada em 13/12) **[NV]**.
- **Manifesto/versionamento**: fragmentos completos fora de
  `assets/manifest.json`; bloco `??` no git em 12/12. Sem merge/commit,
  “criado-embarcado” continua sendo só presença em disco.
- **Rede de implícitos**: 211/214/217 bloqueados por rede (ADR-004/Lightyear
  declarado, não implementado); 215 por formato de log versionado; 218 por
  decisão de portabilidade touch — todos corretos como dormentes, nenhum
  destravado por esta pesquisa.

## 7. Divergências vs 12/12 (o que mudou, o que só foi reconfirmado)

1. **Kenney Input Prompts cresceu e carimbou versão nova [EV].** Em 12/12
   a página era citada sem contagem/versão; em 13/12 ela exibe **1.500
   assets 64×64, v1.5a de 11 July 2026**, com plataformas novas na lista
   (Steam Frame, Switch 2, Quest 1–3…). Não muda o subconjunto curado de
   41 PNGs nem destrava 018 — mas qualquer pin futuro deve referenciar a
   v1.5a, não “a página de 12/12”.
2. **XAG ganhou aviso de migração e carimbo novo [EV].** As páginas
   learn.microsoft.com trazem `updated_at 2026-12-02` (EN) / `2026-12-06`
   (PT-BR/ES/DE) e o aviso “docs agora em docs.xbox.com — página mantida
   como arquivo”. Os **números não mudaram** (101: 26/52, 18/36, 200%;
   102: 4.5/3/3/7; 104: ≤40×2, 200%). Divergência é de *proveniência*:
   citar a URL nova (docs.xbox.com/…/xag-101-text-display) ao implementar,
   mantendo a antiga como espelho arquivado.
3. **MDN “Favicons and touch icons” morreu [EV].** A URL de guia citada em
   pesquisas antigas devolve 404 em 13/12; a autoridade viva é a página
   do elemento `<link>`. Quem copiar o caminho velho quebra a referência.
4. **Apple HIG mudou de regime (camadas/Liquid Glass) [NV-snippet].**
   Séries antigas de tamanhos por dispositivo estão obsoletas frente ao
   mestre único 1024² + máscara do sistema. Sem impacto no canal desktop
   atual — registrado só para ninguém implementar escada de PNGs Apple
   por inércia.
5. **Reconfirmado sem mudança** (não é divergência, é estabilidade):
   WCAG 2.2 segue Recommendation de 12 Dec 2024 com 2.4.11/2.5.8 como AA
   novos; Bevy 0.20.1 segue sem safe-area no core e com widgets headless
   de estado externo; os quatro bloqueios de §6.1 persistem; o checkout
   local segue com `sim` placeholder — portanto **toda** afirmação de
   runtime (200% sem sobreposição, foco não-obscurecido, troca de tema)
   continua **[NV]** até o spike de cliente rodar.
6. **Correção de leitura sobre 1.4.3 “grande”**: a síntese de 12/12
   justapõe “texto ≥4,5:1” e “mínimos 18 px PC / 26 px TV” sem separar as
   duas réguas de “grande”. WCAG grande ≈24 px (18 pt) / 18.5 px bold;
   XAG grande PC = 36 px @1080p. São critérios diferentes com o mesmo
   adjetivo — ao auditar pares texto/fundo, declarar **qual** régua
   concedeu o 3:1.

## 8. [NV] consolidado desta fatia (não canonizar sem resolver)

1. Âncora `sim` 5 linhas (checkout) × `origin/dev` — pré-requisito de
   qualquer prova de runtime; nenhuma captura/placar 200%/daltonismo/cego
   pode sair antes do spike.
2. Semi-paridade multilíngue XAG 102–104 em PT-BR/ES/DE (só 101 lido nas
   3 línguas); números Apple HIG (fetch vazio); páginas Material lidas só
   via snippet de busca.
3. Caminho SVG em `bevy_ui` 0.20.1 provado só por ausência na índice;
   suporte a fonte variável/TTC e comportamento de subset (já [NV] em
   12/12) intocados.
4. Igualdade C1≡C2 (024), exports 24/32/48 px de prompts (018), veredito
   de logotipo PlayStation (018), licença MIT×CC0 no fragmento (018),
   fusão de manifesto + commit do bloco `??`.
5. Regras que só teste com jogador resolve: placares 019/020, leitura em
   cinza de 021, simulações C1–C3 de 024, remapeamento sem redesenho
   (018/210) e a matriz grafo 202/206 (dado sem dono).

## 9. Fontes primárias (verificação 13/12/2026)

- W3C: https://www.w3.org/TR/WCAG22/ ·
  https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ·
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ·
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html ·
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
- Microsoft/Xbox (EN + locales): …/xbox-accessibility-guidelines/101
  (en-us, pt-br, es-es, de-de), /102, /103, /104 — base
  https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/
- Bevy 0.20.1: https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ·
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/struct.UiScale.html ·
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Kenney: https://kenney.nl/assets/input-prompts (CC0, 1.5a)
- Web/OG: https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link ·
  https://ogp.me/
- Condicionais (desktop atual: não aplicável como entregável): Apple HIG
  App icons https://developer.apple.com/design/human-interface-guidelines/app-icons **[NV]**;
  Material https://developers.google.com/fonts/docs/material_icons ,
  https://m3.material.io/styles/icons/designing-icons **[NV-snippet]**
- Locais 12/12 relidos: `docs/research/2026-12-12-assets-insurgencia.md` §7;
  `assets/not-created/010-024__nao-criados-ui-fontes.md`;
  `assets/not-created/200-218__nao-criados-ui-telas.md` (início + tabela).

*Fim. Nenhum asset, código ou regra foi criado/alterado por esta pesquisa;
os bloqueios de §6 seguem dono do spike de cliente/jogador.*
