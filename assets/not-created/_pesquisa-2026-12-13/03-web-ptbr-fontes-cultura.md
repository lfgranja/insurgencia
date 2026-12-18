# Insurgência — Fontes OFL pt-BR, acessibilidade WCAG/XAG pt-BR e cultura viva BR (pesquisa web 13/12/2026)

> **Escopo:** somente pesquisa; nenhum asset foi baixado ou alterado. Fontes lidas antes:
> `docs/research/2026-12-12-assets-insurgencia.md` (§§0.2, 0.4, 7.1, 8.2) e
> `assets/art-direction-brief.md` (§§3, 8, 9).
> **Rótulos:** **[EV]** = verificado ao vivo em 13/12/2026 na URL citada (ou auditado
> localmente nos arquivos já presentes, quando indicado); **[NV]** = não verificado —
> não usar como fato. Acesso em 13/12/2026 em todas as URLs, salvo data de publicação
> da própria página indicada.
> **Método web:** `METADATA.pb` e `OFL.txt` crus de `github.com/google/fonts`, texto
> oficial da OFL (SIL) em `openfontlicense.org`, páginas-specimen do Google Fonts e
> páginas `/about` do Fontsource (HTTP 200 conferido em 13/12/2026), CSS API do Google
> Fonts (`fonts.googleapis.com/css2`, com e sem `User-Agent` de navegador), WCAG 2.2
> pt-BR do W3C/Ceweb.br e XAGs pt-BR em `docs.xbox.com`. Auditoria local de glifos:
> `cmap` dos `.ttf` já vendorizados (não rastreados) via `fontTools`, 13/12/2026.

---

## 1. Fontes OFL com glifos pt-BR

### 1.0 A licença (texto oficial) **[EV]**

Regras que importam para vendorizar no pacote FOSS (síntese §0.4: OFL-1.1 aceita “com
texto junto”) — [SIL OFL 1.1, texto oficial, atual. 9/11/2026](https://openfontlicense.org/open-font-license-official-text/)
e [página inicial OFL](https://openfontlicense.org/) (acesso em 13/12/2026):

1. **Não vender a fonte sozinha** (nem componente, original ou modificada).
2. Pode embutir/redistribuir com qualquer software **desde que cada cópia traga a
   linha de copyright e o texto da licença** (arquivo avulso, cabeçalho legível ou
   metadado facilmente visível).
3. **Nome reservado (RFN):** “Reserved Font Name” é qualquer nome declarado como tal
   após a(s) declaração(ões) de copyright. Nenhuma versão modificada pode usar o(s)
   RFN(s) sem permissão escrita do detentor; a restrição vale só para o nome primário
   apresentado ao usuário.
4. Não usar nome do detentor/autor para promover versão modificada (exceto crédito).
5. **A fonte (modificada ou não, inteira ou em parte) só pode ser distribuída sob a
   OFL** — regra que **não** se aplica a documentos criados com a fonte.
   Versão vigente continua a **1.1 (26/02/2007)**; o site foi renovado (“new OFL
   website”), com FAQ `outubro/novembro de 2026` na página inicial.

### 1.1 Famílias pedidas (§§7.1 e 8.2 da síntese) — licença, subsets, eixos, URLs reais

| Família | Licença e fonte primária **[EV]** | Subsets declarados no `METADATA.pb` | Forma no upstream | Páginas reais (HTTP 200, 13/12/2026) |
|---|---|---|---|---|
| **Noto Sans** | `license: "OFL"`, © 2022 The Noto Project Authors ([github.com/notofonts/latin-greek-cyrillic](https://github.com/notofonts/latin-greek-cyrillic)) — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/METADATA.pb) | cyrillic, cyrillic-ext, devanagari, greek, greek-ext, **latin, latin-ext**, menu, vietnamese; lista `languages:` inclui `"pt_Latn"` | Variável `NotoSans[wdth,wght].ttf` + itálica; eixos `wdth` 62,5–100, `wght` 100–900; release citada `NotoSans-v2.015.zip` | [Specimen](https://fonts.google.com/specimen/Noto+Sans) · [Fontsource /about](https://fontsource.org/fonts/noto-sans/about) (OFL-1.1; “850 languages”, 3.741 glifos) |
| **Noto Sans Mono** | `license: "OFL"`, © 2022 The Noto Project Authors — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmono/METADATA.pb) | cyrillic, cyrillic-ext, greek, greek-ext, **latin, latin-ext**, menu, vietnamese; `pt_Latn` na lista | Variável `NotoSansMono[wdth,wght].ttf` (sem itálica no METADATA); `wdth` 62,5–100, `wght` 100–900; `NotoSansMono-v2.014` | [Specimen](https://fonts.google.com/specimen/Noto+Sans+Mono) · [Fontsource /about](https://fontsource.org/fonts/noto-sans-mono/about) (OFL-1.1; “772 languages”) |
| **Oswald** | `license: "OFL"`, © 2016 The Oswald Project Authors ([github.com/googlefonts/OswaldFont](https://github.com/googlefonts/OswaldFont)) — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb) | cyrillic, cyrillic-ext, **latin, latin-ext**, menu, vietnamese | Variável única `Oswald[wght].ttf`; eixo `wght` **200–700** (ExtraLight→Bold, 6 pesos na specimen) | [Specimen](https://fonts.google.com/specimen/Oswald) · [Fontsource /about](https://fontsource.org/fonts/oswald/about) (OFL-1.1) |
| **Anton** | `license: "OFL"`, © 2020 The Anton Project Authors ([github.com/googlefonts/AntonFont](https://github.com/googlefonts/AntonFont)) — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb) | **latin, latin-ext**, menu, vietnamese | **Estática** `Anton-Regular.ttf` (400), sem eixos | [Specimen](https://fonts.google.com/specimen/Anton) · [Fontsource /about](https://fontsource.org/fonts/anton/about) (OFL-1.1) |
| **Atkinson Hyperlegible Next** | `license: "OFL"`, © 2020-2024 The Atkinson Hyperlegible Next Project Authors — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegiblenext/METADATA.pb) (família adicionada em 2025-01-07) | **latin, latin-ext**, menu (sem vietnamese/cirílico/grego declarados) | Variável normal + itálica `…[wght].ttf`; eixo `wght` 200–800 | [Specimen](https://fonts.google.com/specimen/Atkinson+Hyperlegible+Next) · [Fontsource /about](https://fontsource.org/fonts/atkinson-hyperlegible-next/about) (OFL-1.1; “384 languages”, atual. 18/11/2026) |
| **Archivo** | `license: "OFL"`, © 2020 The Archivo Project Authors, designer Omnibus-Type ([github.com/Omnibus-Type/Archivo](https://github.com/Omnibus-Type/Archivo)) — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb) | **latin, latin-ext**, menu, vietnamese | Variável normal + itálica `Archivo[wdth,wght].ttf`; eixos `wdth` 62–125, `wght` **100–900** | [Specimen](https://fonts.google.com/specimen/Archivo) · [Fontsource /about](https://fontsource.org/fonts/archivo/about) (OFL-1.1) |
| **Archivo Black** | `license: "OFL"`, © 2017 The Archivo Black Project Authors — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/archivoblack/METADATA.pb) | **latin, latin-ext**, menu | **Estática** `ArchivoBlack-Regular.ttf` (400) | [Specimen](https://fonts.google.com/specimen/Archivo+Black) · [Fontsource /about](https://fontsource.org/fonts/archivo-black/about) (OFL-1.1; “one fixed weight”) |
| **Bebas Neue** | `license: "OFL"`, designer Ryoichi Tsunekawa; METADATA: © 2019 The Bebas Neue Project Authors ([github.com/dharmatype/Bebas-Neue](https://github.com/dharmatype/Bebas-Neue)) — [METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb); [OFL.txt no repo google/fonts](https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/OFL.txt) (cabeçalho: “Copyright © 2010 by Dharma Type”) | **latin, latin-ext**, menu | **Estática** `BebasNeue-Regular.ttf` (400) | [Specimen](https://fonts.google.com/specimen/Bebas+Neue) · [Fontsource /about](https://fontsource.org/fonts/bebas-neue/about) (OFL-1.1; “one fixed weight”) |

**Reserved Font Names — resultado da conferência de cabeçalhos [EV]:** nos oito
`OFL.txt` lidos (remotos em `google/fonts` para Anton, Archivo, Archivo Black, Bebas
Neue, Noto Sans, Noto Sans Mono, Oswald e Atkinson Hyperlegible Next), a(s) primeira(s)
linha(s) são só copyright + referência à OFL-1.1 — **nenhum declara
“with Reserved Font Name …”**. Logo, **nas cópias examinadas não há RFN declarado**
para nenhuma das oito. Isso não dispensa, ao vendorizar: (i) copiar o `OFL.txt`
**verbatim da fonte escolhida**; (ii) se um dia houver modificação/subsetização que
gere uma “Modified Version” com nome primário novo, escolher nome que não colida
com nome de família de origem nem usar o nome do autor como endosso (condições 3–4).

### 1.2 Subsetting na distribuição (CSS API) — e por que ele não prova glifo

Com `User-Agent` de navegador atual, `https://fonts.googleapis.com/css2?family=…`
devolve `@font-face` **fatiado por subset com `unicode-range`** (woff2) **[EV,
13/12/2026]**: p.ex. `latin` = `U+0000-00FF, …, U+2000-206F, U+2191, U+2193, …` e
`latin-ext` = `U+0100-02BA, …, U+1E00-1E9F, …` (mesmo gabarito para as 8 famílias;
Oswald acrescenta blocos cirílico/vietnamita, Noto acrescenta grego/devanagari etc.).
Sem UA de navegador, a mesma API devolve **um `.ttf` estático completo por peso**
(p.ex. Oswald 500/600/700, Noto Sans 400/600/700/800). Com `text=…` ela devolve fonte
sob medida só com os caracteres pedidos.

**Armadilha confirmada [EV]:** os `unicode-range` são gabaritos de fatiamento do
serviço, **não** o `cmap` do arquivo. A auditoria local (§1.3) diverge nos dois
sentidos: Anton e Noto Sans Mono vendorizadas **têm** `←→` (U+2190/U+2192) embora o
gabarito liste só `↑↓`; Noto Sans, Oswald e Atkinson vendorizadas **não têm**
`↑↓←→` embora o gabarito liste `↑↓`. Portanto a regra da síntese §7.1 (“não subsetar
sem provar fallback”) precisa virar: **auditar o `cmap` do arquivo efetivamente
vendorizado, glifo a glifo** — subset CSS do Google Fonts/Fontsource não é prova.

### 1.3 Glifos pt-BR/DE — auditoria do `cmap` local (arquivos já presentes) **[EV local, 13/12/2026]**

Conjunto testado = lista da síntese §7.1 + minúsculas pt-BR e `ŠšŽžŒœŸ`:
`ÁÀÂÃÉÊÍÓÔÕÚÇáàâãéêíóôõúçªºßẞ–—‘’“”•×·↑↓←→INSURGÊNCIA`.
Método: `fontTools` (`getBestCmap`) sobre cada `.ttf` em `assets/fonts/**`.

| Arquivo (não rastreado, ver §1.4) | Glifos no cmap | Faltam do conjunto |
|---|---|---|
| `assets/fonts/NotoSans-Regular.ttf` (raiz, o de `font-provenance.md`) | 2.965 | `↑↓←→` |
| `assets/fonts/noto-sans/` Regular/SemiBold/Bold/ExtraBold (v2.015) | 3.094 cada | `↑↓←→` |
| `assets/fonts/oswald/` Medium/SemiBold/Bold (v4.103) | 850 cada | `↑↓←→` |
| `assets/fonts/anton/Anton-Regular.ttf` (v2.116) | 978 | **nenhum** |
| `assets/fonts/noto-sans-mono/` Regular/Bold (v2.014) | 3.490 cada | **nenhum** |
| `assets/fonts/atkinson-hyperlegible-next/` Regular/Bold (v2.001) | **362** cada | `↑↓←→` |

Leitura pt-BR: **todo o núcleo pt-BR** (`Á…ÚÇ`, `á…úç`, `ª º`, minúsculas acentuadas,
`– — ‘ ’ “ ” • × ·`) e o **DE** pedido (`ß`, `ẞ` U+1E9E, `ŠšŽžŒœŸ`) está presente em
**todas** as cópias locais. O que falha é só o subconjunto de **setas**:
presente só em Anton e Noto Sans Mono; ausente em Noto Sans (todas as cópias),
Oswald e Atkinson. Consequência prática: seta como caractere de fonte só pode ser
usada nessas duas famílias locais — nas demais, setas viram **ícone-imagem**
(coerente com §7.1: “emoji nunca é fonte — símbolo vira ícone-imagem”).
Bebas Neue, Archivo e Archivo Black **não estão vendorizadas**, logo o `cmap` delas
continua **[NV]** (esta pesquisa não baixou arquivos).

### 1.4 O que vendorizar continua faltando

Estado local conferido em 13/12/2026 **[EV local]**: além da raiz
`NotoSans-Regular.ttf` + `OFL.txt`, existem **subpastas não rastreadas pelo git**
(`git status`: `?? assets/fonts/{anton,atkinson-hyperlegible-next,noto-sans,noto-sans-mono,oswald}/`),
cada uma com `OFL.txt` próprio:

- **Presentes (não commitadas, sem proveniência registrada):** Noto Sans
  400/600/700/800 estáticas¹ — exatamente os pesos da síntese §7.1; Oswald 500/600/700;
  Anton 400; Noto Sans Mono 400/700; Atkinson Hyperlegible Next 400/700.
  ¹Tabela de nomes das cópias: todos estáticos (sem `fvar`), `family/full/PostScript`
  coerentes, versões 2.015 (Noto), 2.014 (Mono), 4.103 (Oswald), 2.116 (Anton),
  2.001 (Atkinson) — consistentes com as releases citadas nos `METADATA.pb`.
- **Ausentes ○:** **Archivo** (pesos/estilos para lettering da §8.2 nem sequer
  especificados — upstream é variável `wdth`+`wght` 100–900 com itálica separada;
  vendorizar exige instanciar estáticos), **Archivo Black 400** e **Bebas Neue 400**.
- **Duplicata a resolver:** a Regular da raiz (607 KB, SHA-256
  `478c558e…f3823`, a mesma de `docs/governance/font-provenance.md`) **e** a de
  `noto-sans/` (631 KB, hash distinto, mesma versão 2.015; a da raiz traz
  `ttfautohint v1.8.4.7`, a outra não). Manter uma só linhagem e atualizar
  `font-provenance.md`, que hoje documenta só a Regular da raiz.
- **`COPYRIGHT.txt:14` continua desatualizado [EV local]:** “não há assets de
  terceiros versionados” — falso mesmo só contando a fonte OFL da raiz; com as
  subpastas, falso em dobro. Correção prevista na síntese §0.2, ainda pendente.
- **Atkinson com 362 glifos:** contagem muito menor que Oswald (850) e Noto (3 mil+);
  cobre o conjunto pt-BR pedido (§1.3) mas **não** cirílico/vietnamita e tem só
  47 KB contra ~112 KB da variável upstream no Fontsource **[EV Fontsource]** →
  origem/instanciação da cópia local **[NV]**; “completa” no sentido da §7.1 não está
  provada.
- **Itálicas:** nenhuma cópia local tem itálica (Noto Sans, Archivo e Atkinson têm
  itálica no upstream). A síntese não pede itálica (§7.1 só corpo/display/números) —
  registrar como decisão, não como falta oculta.
- **Rota de instanciação [NV]:** Oswald, Noto Sans, Noto Sans Mono, Atkinson e Archivo
  são variáveis no upstream/`METADATA.pb`; os `.ttf` estáticos locais vieram de algum
  serviço que instancia pesos (Google Fonts CSS sem UA ou Fontsource) — **qual,
  com quais checksums, não está registrado** em manifesto nenhum. Antes de commitar:
  linha por arquivo em manifesto (origem, hash, `OFL.txt`, versão) conforme síntese
  §§0.4/11 — hoje só a Regular da raiz tem proveniência documentada.

---

## 2. Acessibilidade e localização — números exatos (WCAG 2.2 pt-BR × XAG pt-BR)

### 2.1 WCAG 2.2 em português (tradução autorizada W3C/Ceweb.br) **[EV]**

- URL vigente: [https://www.w3.org/Translations/WCAG22-pt-BR/](https://www.w3.org/Translations/WCAG22-pt-BR/)
  — organização líder **Ceweb.br**, coordenador Reinaldo Ferraz; versão publicada
  **27/03/2025** (snapshot `…-20250327/`); original inglês: Recomendação W3C de
  **05/10/2023** (`https://www.w3.org/TR/2023/REC-WCAG22-20231005/`). A própria
  página avisa: é tradução autorizada e, **em caso de controvérsia, prevalece o
  inglês**. Errata pt-BR linkada na página: `https://ceweb.br/pagina/erratawcag22-ptbr/`.
- Portal BR útil (correspondência WCAG × norma ABNT NBR 17225, publicada
  11/03/2025): [Ceweb.br — WCAG 2.2 e ABNT 17225](https://todosnaweb.ceweb.br/publicacoes/wcag-2-2-abnt-17225)
  **[EV]** — afirma que nada na norma é exclusivo do Brasil: cumprir WCAG já cumpre
  o correspondente brasileiro.

Critérios com número exato relevantes às §§7/5.2 da síntese e ao brief §3/§8
(texto extraído da página pt-BR acima, acesso 13/12/2026):

| Critério (nível) | Número exato |
|---|---|
| 1.4.1 Uso de cores (A) | cor **nunca** como único meio de transmitir informação/indicar ação/distinguir elemento |
| 1.4.3 Contraste mínimo (AA) | texto/imagem de texto **≥ 4,5:1**; **texto ampliado ≥ 3:1**; secundário (inativo/decorativo/invisível) e logotipo sem requisito. “Ampliado” = **≥18 pt**, ou **≥14 pt em negrito** (glossário) |
| 1.4.6 Contraste melhorado (AAA) | **≥ 7:1**; ampliado **≥ 4,5:1**; mesmas isenções de 1.4.3 |
| 1.4.11 Contraste não textual (AA) | **≥ 3:1** contra cor(es) adjacente(s) para componentes de UI e partes de gráficos necessárias ao entendimento (exceto inativo sob 1.4.11/isenções usuais) |
| 1.4.4 Redimensionar texto (AA) | texto redimensionável até **200% sem perda**, exceto legendas e imagens de texto |
| 1.4.10 Realinhar/Reflow (AA) | sem rolagem 2D a **320 px CSS** (vertical; = 1.280 px com zoom 400%) / **256 px CSS** (horizontal) |
| 1.4.12 Espaçamento de texto (AA) | sem perda ao impor: entrelinha **≥1,5×** a fonte; parágrafo **≥2×** a fonte; entre letras **≥0,12×**; entre palavras **≥0,16×** |
| 1.2.2 Legendas pré-gravadas (A) | legendas para **todo** áudio pré-gravado em mídia sincronizada (exceto mídia que já é alternativa textual identificada) |
| 2.4.11 Foco não obscurecido mínimo (AA) | componente focado **não fica totalmente escondido** pelo conteúdo do autor |
| 2.4.12 Foco não obscurecido melhorado (AAA) | **nenhuma parte** do componente focado é escondida |
| 2.4.7 Foco visível (AA) | indicador de foco por teclado visível |
| 2.4.13 Aparência do foco (AAA) | indicador ≥ perímetro de **2 px CSS** de espessura e contraste **≥3:1** entre estados com/sem foco |
| 2.5.8 Tamanho do alvo mínimo (AA) | **≥24×24 px CSS** (com exceções de espaçamento/equivalente/em-linha/essencial/agente) |
| 2.5.5 Tamanho do alvo melhorado (AAA) | **≥44×44 px CSS** (mesmas famílias de exceção) |

### 2.2 XAGs em português (Microsoft) — onde moram e números exatos **[EV]**

**Mudança de endereço:** as páginas antigas em `learn.microsoft.com/pt-br/xbox/…`
carregam o aviso (em inglês na versão arquivada) de que “XBOX Docs are now on
docs.xbox.com! … archive … no longer being updated” **[EV via busca, 13/12/2026]**.
A fonte pt-BR vigente é `docs.xbox.com/pt-BR/…` — a síntese §14 deve atualizar as
URLs. As quatro diretrizes (acesso 13/12/2026):

- [XAG 101 — exibição de texto](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display)
- [XAG 102 — contraste](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast)
- [XAG 103 — sinais adicionais (multissensoriais)](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues)
- [XAG 104 — legendas e legendas descritivas](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions)
- Índice geral: [Diretrizes de acessibilidade do XBOX](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xbox-accessibility-guidelines)

| Diretriz | Número exato (pt-BR) |
|---|---|
| **101 tamanho mínimo** (altura do corpo = descendente + altura-x + ascendente, medida em captura; contorno só conta se contraste **> 2:1**; lupa da plataforma **não** substitui) | Console 1080p **26 px** / 4K **52 px**; PC-VR 1080p **18 px** / 4K **36 px**; móvel-streaming 100/200/400 DPI = **18/36/72 px**; escalar linear com o DPI |
| **101 escala** | redimensionável até **200% do mínimo** sem perda; ícones/glifos idem e texto dentro de ícone/glifo obedece o mínimo; nunca rolagem nos dois eixos na mesma UI |
| **101 espaçamento** (blocos >2 linhas) | largura da linha **≤80 caracteres** (40 p/ CJK), a 100%, sem contar espaços; entrelinha **≥1,5×** (ascendente a ascendente); entre parágrafos **≥2× o espaçamento entre linhas**; entre letras **≥0,12×** a fonte; entre palavras **≥0,16×**. Configurável pelo jogador é o preferido |
| **101 estilo** | ≥1 opção **sem serifa**; fonte estilizada exige alternativa não estilizada; **“todas as fontes incluem conjuntos de caracteres completos para todos os idiomas compatíveis”** (apoio direto à auditoria §1.3); capitalização de frase, não TUDO EM MAIÚSCULAS (rótulo de 1–2 palavras isento) |
| **102 contraste mínimo** | padrão **4,5:1**; grande escala **3:1**; **inativo/desabilitado 3:1**; placeholder/entrada **4,5:1** (3:1 em grande escala); **modo de alto contraste ≥7:1 para todos os elementos de UI** |
| **102 “grande escala” XAG** | Console 1080p **52 px** / 4K **104 px**; PC-VR 1080p **36 px** / 4K **72 px**; móvel 100/200/400 DPI = **36/72/144 px** — **bem maior** que o “ampliado” da WCAG (§2.1) |
| **102 medição** | em fundo não sólido, medir contra a parte de **menor** contraste; seguir contraste do sistema na inicialização; cores de texto/fundo configuráveis; imagens não devem conter texto (exceto logotipo); vermelho+verde juntos costumam falhar — somar forma/texto (XAG 103) |
| **103 multissensorial** | informação importante em **≥2 canais** (texto, símbolos, cor, elementos de tela, áudio espacial, sons distintos, háptica, narração); cor **nunca** sozinha; conteúdo visual crítico também em canal não visual; conteúdo só de forma+posição ainda exige canal não visual; desabilitado acinzentado exige ícone/rótulo extra; cores configuráveis pelo jogador |
| **104 legendas** | para **toda** fala; descritivas para todo som importante não comunicado visualmente; identificar quem fala (re-rotular só após pausa **≥1–2 min**); indicador espacial (`< >` ou descritor); cor nunca sozinha |
| **104 apresentação** | ≤**40 caracteres/linha**, ≤**2 linhas** (**3** em casos excepcionais), quebra manual preferida, caso misto (não TUDO EM MAIÚSCULAS), ≥1 opção sem serifa, fundo sólido atrás do texto com cor configurável, opacidade **0–100%** configurável, escalável a **≥200% do mínimo**, habilitável por padrão/antes da 1ª cinemática, usar padrão da plataforma quando possível, prévia do estilo |

### 2.3 Divergências WCAG × XAG a não confundir (síntese §7.3)

1. **“Texto grande” tem duas réguas.** WCAG: ≥18 pt (≈24 px) ou ≥14 pt negrito →
   3:1 basta. XAG: só ≥36 px (PC 1080p) / ≥52 px (console 1080p) contam como grande
   escala para 3:1 **[EV §§2.1–2.2]**. Aplicar a exceção WCAG a um texto de 26 px
   “passa” na WCAG e **reprova** na XAG 102. O brief (§3) mediu tudo a ≥4,5:1 para
   texto comum — sem violação, mas a exceção de texto ampliado não foi citada.
2. **Elemento inativo:** WCAG 1.4.3/1.4.11 isenta texto secundário/inativo; XAG 102
   exige **3:1 mesmo para inativo/desabilitado** **[EV]**. Alvo travado/cadeado da
   loja (síntese §7.3) precisa dos 3:1 na XAG, não da isenção WCAG.
3. **7:1 “configurável”:** na WCAG, 7:1 é 1.4.6 (AAA, só texto); na XAG 102, ≥7:1 é
   o **modo de alto contraste para toda a UI** quando habilitado **[EV]**. A frase
   da síntese (“alto contraste 7:1 configurável”) descreve a XAG, não o piso WCAG AA.
4. **Espaçamento de parágrafo:** WCAG 1.4.12 = ≥2× o **tamanho da fonte**; XAG 101 =
   ≥2× o **espaçamento entre linhas** (logo ≥3× a fonte se a entrelinha for 1,5×)
   **[EV]**. São pisos diferentes; atender aos dois = usar o maior (XAG).
5. **Foco “não obscurecido”:** AA (2.4.11) reprova só o foco **totalmente** escondido;
   “nenhuma parte escondida” é AAA (2.4.12) **[EV]** — a síntese §7.3 não distingue.
6. **Tamanho mínimo de texto:** os 18 px (PC) / 26 px (TV) da síntese são **altura do
   corpo em px de captura** na XAG 101, não `font-size` CSS genérico; e a WCAG não
   fixa px mínimo de texto em lugar nenhum (fixa 200% em 1.4.4) **[EV]**.
7. **Legendas:** “≤2 linhas” da síntese omite o teto de **40 caracteres/linha** e a
   exceção de 3 linhas da XAG 104, e o par **fundo configurável + opacidade 0–100%**
   **[EV]**.

---

## 3. Cultura viva BR — encomendas futuras (só fontes primárias/institucionais)

> Regra desta seção: **nenhum contato pessoal de mestre foi inventado ou listado**.
> Os únicos interlocutores nomeados são associações/comitês citados pelo Iphan/MinC
> em notícia oficial; contato concreto = via essas entidades e/ou superintendências
> do Iphan. Telefone/e-mail pessoal de detentor: **[NV]** — não consta aqui.

### 3.0 Marco institucional de consulta/cessão **[EV]**

- **Base legal:** Constituição art. 216 (patrimônio imaterial; poder público **com a
  colaboração da comunidade**) e **Decreto nº 3.551/2000** — [Planalto](https://www.planalto.gov.br/ccivil_03/decreto/d3551.htm):
  quatro Livros de Registro (Saberes, Celebrações, Formas de Expressão, Lugares),
  art. 5º título “Patrimônio Cultural do Brasil”, art. 7º revalidação **≥ a cada 10 anos**.
- **Princípios PNPI — Portaria Iphan nº 200/2016** [PDF oficial](https://www.gov.br/iphan/pt-br/patrimonio-cultural/patrimonio-imaterial/portaria_n_200_de_15_de_maio_de_2016.pdf/@@display-file/file)
  (acesso 13/12/2026): participação social dos detentores como **“condição sine qua
  non”**; reconhecimento exige “**construção de anuência prévia e informada**”;
  registro “pressupõe anuência da comunidade detentora”; edital PNPI exige
  “comprovação da participação e do **consentimento prévio** das comunidades
  envolvidas ou das instituições que as representam”, com anuência **representativa**
  e **documentada** (esclarecimento prévio + assinaturas recolhidas — ver também o
  FAQ do Edital PNPI 2023 no mesmo portal). “Detentores” = comunidades/grupos/
  coletividades com relação direta à produção/reprodução do bem, principais
  responsáveis pela transmissão — definição que a encomenda deve respeitar ao
  escolher **quem** assina a cessão (não basta “um artista inspirado na tradição”).
- **Instrução técnica — Resolução Iphan nº 001/2006:** art. 4º, VII exige “declaração
  formal de representante de comunidade produtora … expressando interesse e anuência”;
  art. 10 exige **colher todas as autorizações de uso de imagem, som e falas**
  registradas e ceder direitos de instrução ao Iphan “resguardado o crédito de autor”
  [PDF oficial](https://www.gov.br/iphan/pt-br/patrimonio-cultural/patrimonio-imaterial/legislacoes-e-documentos-de-referencia/resolucao_001_de_3_de_agosto_de_2006-1.pdf/@@display-file/file).
  Para o jogo, o análogo correto é: cessão escrita cobrindo **gravação, imagem,
  voz/fala e repertório**, com crédito preservado — não só “inspiração”.
- **Limite do registro:** o verbete institucional “Propriedade Intelectual” (Centro
  Lucio Costa/Iphan, [gov.br](https://www.gov.br/iphan/pt-br/unidades-especiais/centro-lucio-costa/dicionario-do-patrimonio/verbetes/p/propriedade-intelectual),
  atual. 09/07/2024) registra que **não há legislação específica** de PI para saberes
  tradicionais no Brasil, que as negociações são **caso a caso** e que os benefícios
  de instrumentos de PI **não são automáticos** com o registro de patrimônio; o
  registro não transforma a manifestação em material livre de uso comercial.
  Tradução para a síntese §6: “encomenda a mestres reais, paga, com crédito coletivo
  e cessão CC0/BY das 4 camadas” continua sendo **política do projeto** (§0.4), e
  precisa ainda da anuência prévia informada do coletivo detentor — as duas coisas,
  não uma no lugar da outra.

### 3.1 Maracatu Nação **[EV — Iphan, acesso 13/12/2026]**

- Registrado como Patrimônio Cultural do Brasil em **2014** (Livro das Formas de
  Expressão; 03/12/2014 na ficha do plano de salvaguarda) e, notícia nova,
  **inscrito em 02/12/2026** na Lista Representativa do Patrimônio Cultural
  Imaterial da Humanidade (Unesco, 21ª sessão, Xiamen, China, 1–5/12/2026):
  [“Maracatu Nação é eleito Patrimônio Cultural Imaterial da Humanidade”](https://www.gov.br/iphan/pt-br/assuntos/noticias/maracatu-nacao-e-eleito-patrimonio-cultural-imaterial-da-humanidade)
  (publicado 02/12/2026).
- Candidatura construída por MinC/Iphan + Governo de Pernambuco/Fundarpe +
  comunidades detentoras **por meio de** AMO (Associação dos Maracatus de Olinda),
  Amanpe (Associação dos Maracatus Nação de Pernambuco) e Umana (União dos
  Maracatus Nação) — mesmas três entidades na matéria de 02/12/2026.
- Elementos que **não** são “tambor genérico”: batuque de alfaias, gonguês, taróis,
  caixas de guerra, mineiros e ganzás no **baque virado**, toadas de transmissão oral
  e **calungas** — bonecas ritualísticas de “profundo valor simbólico, associadas à
  memória ancestral e à proteção espiritual das nações”. Uso de calunga, toada ou
  desenho de cortejo em asset sem anuência das nações/associações acima contraria o
  marco §3.0. Rota institucional: AMO/Amanpe/Umana + Fundarpe + Iphan-PE.

### 3.2 Frevo **[EV — Iphan, acesso 13/12/2026]**

- Patrimônio Cultural do Brasil desde **2007** e da Humanidade (Unesco) desde
  **2012**; **revalidado em 31/08/2021** (97ª reunião do Conselho Consultivo; processo
  de revalidação decenal do Decreto 3.551/2000, com consulta pública e participação
  convocada dos detentores): [matéria de revalidação](https://www.gov.br/iphan/pt-br/assuntos/noticias/tambor-de-crioula-frevo-e-oficio-das-paneleiras-de-goiabeiras-sao-revalidados-como-patrimonio-cultural-do-brasil).
- **Plano de Salvaguarda revisado em 2024**: IV Encontro do Plano Integrado de
  Salvaguarda do Frevo (Recife, 28–29/09/2024, +70 participantes), com informações
  “validadas … por meio de consultas públicas e audiências”, oficinas de transmissão
  de saberes em 2023 e **recomposição do Comitê Gestor de Salvaguarda do Frevo**
  (novos segmentos: economia criativa, mídias sociais, comunicação, tecnologias e
  produção cultural; música subdividida em canto/intérprete/composição e orquestras):
  [matéria do encerramento da revisão](https://www.gov.br/iphan/pt-br/assuntos/noticias/evento-encerra-o-processo-de-revisao-do-plano-de-salvaguarda-do-frevo-em-recife-pe)
  (publicado 04/10/2024).
- Rota institucional: Comitê Gestor de Salvaguarda do Frevo + Iphan-PE (a matéria
  registra “crescente protagonismo dos detentores nas articulações”). Estilos
  nomeados pelo Iphan: frevo de rua, frevo de bloco e frevo-canção — encomenda de
  “som de frevo” deve dizer qual deles, com orquestra/intérprete/compositor
  remunerado e anuente, não síntese genérica.

### 3.3 Congada — título atual: Saberes do Rosário **[EV — Iphan, acesso 13/12/2026]**

- Pedido de registro entregue em **2008** (Secretaria Municipal de Cultura de
  Uberlândia); instrução técnica com recorte **GO/MG/SP** e seminários com a
  comunidade reinadeira/congadeira: [matéria do processo (2022)](https://www.gov.br/iphan/pt-br/assuntos/noticias/congado-congadas-reinados-podem-se-tornar-patrimonio-cultural-do-brasil).
- **Registrado em 17/06/2025**, por unanimidade (109ª reunião do Conselho
  Consultivo), como **“Saberes do Rosário: Reinados, Congados e Congadas”** (Livro
  dos Saberes): [matéria do registro](https://www.gov.br/iphan/pt-br/assuntos/noticias/saberes-do-rosario-reinados-congados-e-congadas-e-registrado-como-patrimonio-cultural-do-brasil-1)
  (publicado 17/06/2025). Em agosto/2025 o Iphan entregou certificados a cerca de
  **80 guardas/ternos/associações e irmandades detentoras** — a matéria sinaliza
  que o universo de detentores é plural e **não cabe numa assinatura só**.
- Conteúdo sensível: devoção a Nossa Senhora do Rosário e santos negros (São
  Benedito, Santa Efigênia), coroações de reis/rainhas congos, alvoradas, levantamento
  de bandeiras, rezas; grupos rituais nomeados: massambiques, congos, catopês,
  marujos, caboclos, tamborzeiros, pifeiros e reinados, com tambores/caixas e
  indumentárias ornamentadas. Rota institucional: guardas/irmandades detentoras via
  superintendências do Iphan em MG/GO/SP e plano de salvaguarda em construção
  (compromisso público do Iphan na matéria do registro). Nomes, telefones e e-mails
  de lideranças individuais: **[NV]** — não levantados aqui de propósito.

---

## 4. Divergências e atualizações vs. síntese de 12/12/2026

1. **Bebas Neue sai do [NV] (§§8.2/13.5) na licença, não no glifo.** Em 13/12/2026 a
   família é **OFL-1.1 [EV]** em três fontes primárias independentes (`METADATA.pb`,
   `OFL.txt`, Fontsource) — a síntese marcava “Bebas Neue [NV] até confirmar”.
   O que continua **[NV]**: o `cmap` do arquivo concreto a vendorizar (não baixado).
2. **Estoque de fontes mudou depois da auditoria §0.2.** “Único asset externo ativo…
   só peso 400” → em 13/12/2026 há subpastas não rastreadas com **todos os pesos de
   §7.1** (Noto 400/600/700/800; Oswald 500/600/700; Anton 400; Mono 400/700;
   Atkinson 400/700) **[EV local]**. Mas: não estão commitadas, sem manifesto/
   proveniência, a Regular da raiz **diverge em hash** da Regular de `noto-sans/`,
   e `COPYRIGHT.txt:14` segue dizendo que não há assets de terceiros.
3. **Auditoria de glifos (§7.1) resolvida parcialmente — com surpresa nas setas.**
   pt-BR e DE pedidos estão em todas as cópias locais **[EV local]**; **`↑↓←→`
   faltam em Noto Sans, Oswald e Atkinson** e sobram em **Anton e Noto Sans Mono**.
   O `unicode-range` do Google Fonts (que lista `↑↓` para todas) **não** bate com o
   `cmap` local nos dois sentidos — provar glifo por CSS de terceiro está refutado
   como método (§1.2).
4. **“Completos, não subsetados” (§7.1) não está provado para o que está em disco.**
   Atkinson local tem só 362 glifos e 47 KB (upstream variável ~112 KB) **[EV
   local/Fontsource]**; a rota de instanciação dos estáticos (Google Fonts ×
   Fontsource, checksums) é **[NV]**. Archivo nem tem pesos definidos na síntese e
   é variável `wdth`+`wght` com itálica — falta decisão + instanciação.
5. **RFN (§7.1 “conferir”): conferido.** Nenhum dos oito `OFL.txt` examinados
   declara Reserved Font Name **[EV]** — retira o item do [NV] consolidado §13.5
   **na parte de licença/RFN** (Archivo/Black/Bebas instantaneamente vendorizáveis
   quanto à licença; resta o `cmap`).
6. **Cabeçalho Bebas com duas autorias:** METADATA diz “© 2019 The Bebas Neue
   Project Authors (dharmatype/Bebas-Neue)”; o `OFL.txt` do mesmo repositório diz
   “Copyright © 2010 by Dharma Type” **[EV]**. Ao copiar, prevalece o conjunto da
   fonte escolhida — não “corrigir” um pelo outro.
7. **XAG mudou de casa.** Síntese §14 aponta XAG sem URL/host; em 13/12/2026 o
   canônico pt-BR é `docs.xbox.com/pt-BR/…` e o arquivo em
   `learn.microsoft.com/pt-br/xbox/…` avisa que não é mais atualizado **[EV]**.
   Números centrais §7.3 conferem, mas com as precisões da §2.3 (duas réguas de
   “texto grande”, inativo 3:1 na XAG, foco AA×AAA, 40 caracteres/linha e 3ª linha
   excepcional nas legendas, fundo/opacity configuráveis).
8. **WCAG pt-BR existe e é recente.** A síntese cita `w3.org/TR/WCAG22` (inglês);
   a tradução autorizada Ceweb.br/W3C está na versão de **27/03/2025** e a ABNT
   NBR 17225 (11/03/2025) não acrescenta exigência exclusiva brasileira **[EV]**.
   Em controvérsia de tradução, o inglês prevalece (aviso da própria página).
9. **Maracatu Nação ganhou status mundial dez dias antes da síntese — e a síntese
   não registrou.** Inscrição Unesco em **02/12/2026** **[EV §3.1]**; a síntese de
   12/12 tratava cultura viva BR só de forma genérica (§6). Congada idem: título
   vigente é **Saberes do Rosário: Reinados, Congados e Congadas (17/06/2025)**,
   com recorte GO/MG/SP **[EV §3.3]** — usar esse título, não “congada” solta,
   em qualquer crédito/brief de encomenda. Frevo: plano revisado e comitê
   recomposto em **2024** **[EV §3.2]** são o interlocutor atual, não o plano de 2012.
10. **OFL “mesma licença de sempre”, site novo.** A versão continua 1.1 de
    26/02/2007, mas o texto oficial foi atualizado em 09/11/2026 e a FAQ em
    nov/2026 no domínio renovado `openfontlicense.org` **[EV §1.0]** — snapshots
    de licença no manifesto devem vir do site/arquivo vigente, com data.

---

## 5. Fontes primárias consultadas (acesso 13/12/2026)

**Fontes/listas:** `raw.githubusercontent.com/google/fonts/main/ofl/{notosans,notosansmono,oswald,anton,atkinsonhyperlegiblenext,archivo,archivoblack,bebasneue}/METADATA.pb`
e `…/OFL.txt` (mesmas famílias) · [fonts.google.com/specimen/…](https://fonts.google.com/specimen/Bebas+Neue)
(8 famílias, HTTP 200) · [fontsource.org/fonts/…/about](https://fontsource.org/fonts/bebas-neue/about)
(8 famílias, HTTP 200) · [openfontlicense.org/open-font-license-official-text](https://openfontlicense.org/open-font-license-official-text/) ·
`fonts.googleapis.com/css2` (com/sem UA de navegador e com `text=`).
**Acessibilidade:** [WCAG22-pt-BR (W3C/Ceweb.br)](https://www.w3.org/Translations/WCAG22-pt-BR/) ·
[Ceweb.br × ABNT 17225](https://todosnaweb.ceweb.br/publicacoes/wcag-2-2-abnt-17225) ·
[docs.xbox.com XAG 101](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display) ·
[102](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast) ·
[103](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues) ·
[104](https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions).
**Cultura/portais BR oficiais:** [Decreto 3.551/2000 (Planalto)](https://www.planalto.gov.br/ccivil_03/decreto/d3551.htm) ·
[Portaria Iphan 200/2016 (PDF)](https://www.gov.br/iphan/pt-br/patrimonio-cultural/patrimonio-imaterial/portaria_n_200_de_15_de_maio_de_2016.pdf/@@display-file/file) ·
[Resolução Iphan 001/2006 (PDF)](https://www.gov.br/iphan/pt-br/patrimonio-cultural/patrimonio-imaterial/legislacoes-e-documentos-de-referencia/resolucao_001_de_3_de_agosto_de_2006-1.pdf/@@display-file/file) ·
[verbete Propriedade Intelectual (Iphan)](https://www.gov.br/iphan/pt-br/unidades-especiais/centro-lucio-costa/dicionario-do-patrimonio/verbetes/p/propriedade-intelectual) ·
[Maracatu UNESCO 02/12/2026](https://www.gov.br/iphan/pt-br/assuntos/noticias/maracatu-nacao-e-eleito-patrimonio-cultural-imaterial-da-humanidade) ·
[Frevo revalidação 2021](https://www.gov.br/iphan/pt-br/assuntos/noticias/tambor-de-crioula-frevo-e-oficio-das-paneleiras-de-goiabeiras-sao-revalidados-como-patrimonio-cultural-do-brasil) ·
[Frevo plano 2024](https://www.gov.br/iphan/pt-br/assuntos/noticias/evento-encerra-o-processo-de-revisao-do-plano-de-salvaguarda-do-frevo-em-recife-pe) ·
[Congada processo 2022](https://www.gov.br/iphan/pt-br/assuntos/noticias/congado-congadas-reinados-podem-se-tornar-patrimonio-cultural-do-brasil) ·
[Saberes do Rosário registro 2025](https://www.gov.br/iphan/pt-br/assuntos/noticias/saberes-do-rosario-reinados-congados-e-congadas-e-registrado-como-patrimonio-cultural-do-brasil-1).
**Local (EV):** `assets/fonts/**` (`git status`, hashes, `cmap` via fontTools),
`docs/governance/font-provenance.md`, `COPYRIGHT.txt:14`.
