# 007 (parcial — só fontes) — Spike de formato de fonte no Bevy 0.20.1

> Escopo deste executor: **somente a perna de fontes** dos briefings
> 007/010/011/012 (`docs/research/briefings-assets-2026-12-12/`).
> A perna de textura/KTX2 do 007 **não** foi executada — segue **[NV]** para
> outro executor (PNG embutido × KTX2 externo, encoder, sampler/repeat, normal
> GL × sRGB: nenhum item provado aqui).

## 1. O que o loader aceita — [EV docs.rs revalidado em 2026-12-12]

- `FontLoader::extensions()` = `&["ttf", "otf"]` (linhas 38–40 do fonte de
  `bevy_text` 0.20.1) — **revalidado ao vivo** em
  https://docs.rs/bevy_text/0.20.1/src/bevy_text/font_loader.rs.html :
  `fn extensions(&self) -> &[&str] { &["ttf", "otf"] }`.
- O cliente atual já carrega uma `.ttf` assim
  (`crates/cliente/src/main.rs:567`, `fontes.load("fonts/NotoSans-Regular.ttf")`) **[EV local]**.
- **Variável / TTC / fallback de glifo ausente no Bevy 0.20.1: [NV].**
  A existência de tipos de variação na API não prova que o loader carregue uma
  `.ttf` variável ou uma collection como asset único (007 §4), e nenhum
  comportamento de fallback foi exercitado em engine neste executor
  (vedado editar código/cliente). Mitigação adotada, conforme 007/010/011/012:
  **só estáticos completos por peso, sem subset**.

## 2. O que a auditoria local provou — [EV local, 2026-12-12]

Todos os 12 TTFs entregues (abaixo) **abrem no fontTools 4.61.1** e no Pillow
12.3.0 (`ImageFont.truetype`), não são variáveis (`fvar`/`gvar` removidos pela
instanciação), e têm o peso conferido por duas vias independentes — name table
(nameID 1/2/4/6) e `OS/2.usWeightClass` — conforme a tabela gerada em
`tools/originals/fontes-007/auditoria-glifos.md`:

| Arquivo | nameID 4 | nameID 6 | OS/2 |
|---|---|---|---|
| `assets/fonts/noto-sans/NotoSans-Regular.ttf` | Noto Sans Regular | NotoSans-Regular | 400 |
| `assets/fonts/noto-sans/NotoSans-SemiBold.ttf` | Noto Sans SemiBold | NotoSans-SemiBold | 600 |
| `assets/fonts/noto-sans/NotoSans-Bold.ttf` | Noto Sans Bold | NotoSans-Bold | 700 |
| `assets/fonts/noto-sans/NotoSans-ExtraBold.ttf` | Noto Sans ExtraBold | NotoSans-ExtraBold | 800 |
| `assets/fonts/oswald/Oswald-Medium.ttf` | Oswald Medium | Oswald-Medium | 500 |
| `assets/fonts/oswald/Oswald-SemiBold.ttf` | Oswald SemiBold | Oswald-SemiBold | 600 |
| `assets/fonts/oswald/Oswald-Bold.ttf` | Oswald Bold | Oswald-Bold | 700 |
| `assets/fonts/anton/Anton-Regular.ttf` | Anton Regular | Anton-Regular | 400 |
| `assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf` | Noto Sans Mono Regular | NotoSansMono-Regular | 400 |
| `assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf` | Noto Sans Mono Bold | NotoSansMono-Bold | 700 |
| `assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf` | Atkinson Hyperlegible Next Regular | AtkinsonHyperlegibleNext-Regular | 400 |
| `assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf` | Atkinson Hyperlegible Next Bold | AtkinsonHyperlegibleNext-Bold | 700 |

Isso prova formato/peso localmente; **não** prova carregamento nem renderização
em engine — smoke no cliente e amostras visuais 18/26/36/72 px seguem **[NV]**
(dependem dos IDs de integração 013/022, fora do escopo vedado a código).

## 3. Fontes-fonte e instanciação — [EV local]

Paths oficiais no repo `github.com/google/fonts`, todos com **HTTP 200**
(`curl -sIL`) em 2026-12-12 — **nenhum 404**, logo nenhuma consulta de fallback
à API/lista do repo foi necessária:

| Família | Arquivo-fonte (raw `…/main/ofl/<fam>/`) | SHA-256 do fonte |
|---|---|---|
| Noto Sans | `notosans/NotoSans[wdth,wght].ttf` | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| Oswald | `oswald/Oswald[wght].ttf` | `5b38c246e255a12f5712d640d56bcced0472466fc68983d2d0410ec0457c2817` |
| Anton | `anton/Anton-Regular.ttf` (estática única) | `a4ba3a92350ebb031da0cb47630ac49eb265082ca1bc0450442f4a83ab947cab` |
| Noto Sans Mono | `notosansmono/NotoSansMono[wdth,wght].ttf` | `2cb2adb378a8f574213e23df697050b83c54c27df465a2015552740b2769a081` |
| Atkinson Hyperlegible Next | `atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext[wght].ttf` | `5a455d1cfa099b601ab70751bb9673e8fe1854dc4500c80e1a220d0d75e31745` |

Instanciação reproduzível:
`tools/originals/fontes-007/instanciar.py` (`fontTools.varLib.instancer`,
`updateFontNames=True`; Noto Sans/Mono com `wdth=100`;
Anton = cópia direta). Eixos conferidos no `fvar` de cada fonte:
Noto Sans `wght 100–900 × wdth 62,5–100`, Oswald `wght 200–700`,
Atkinson `wght 200–800`, Mono `wght 100–900 × wdth 62,5–100` **[EV local]**.

> Divergência registrada: os briefings 010–012 listam os arquivos planos em
> `assets/fonts/`; a instrução do orquestrador desta execução mandou entregar
> em **subpastas por família** (`noto-sans/`, `oswald/`, `anton/`,
> `noto-sans-mono/`, `atkinson-hyperlegible-next/`). Vale a subpasta: a
> integração (013+) deve referenciar esses caminhos. O gate
> `scripts/ci/check_asset_manifest.py` exige `OFL.txt` companheiro na pasta do
> binário para licença OFL — satisfeito nas 5 subpastas.

## 4. Equivalência do Regular instanciado × o que o cliente carrega hoje

- `assets/fonts/NotoSans-Regular.ttf` (raiz, carregado hoje): **intocado**,
  SHA-256 `478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823`,
  621572 bytes (confere com `docs/governance/font-provenance.md`) **[EV local]**.
- `assets/fonts/noto-sans/NotoSans-Regular.ttf` (instanciado de
  `NotoSans[wdth,wght].ttf` do `google/fonts@main` em 2026-12-12):
  646160 bytes, nameID 0/1/2/4/6 **idênticos** aos do arquivo da raiz
  (copyright 2022 The Noto Project Authors, `Noto Sans Regular`,
  `NotoSans-Regular`); cmap = 3094 glifos contra 2965 do arquivo da raiz —
  superconjunto (+129, ex.: bloco devanagari), **mesma** ausência da bateria
  exigida (setas). Equivalência funcional, **não** byte-identical: trocar a
  raiz pela subpasta é decisão de integração, não deste spike.

## 5. Auditoria de glifos — resultado e faltas (sem mascarar)

Método e tabela completa por fonte × caractere:
`tools/originals/fontes-007/audit_glyphs.py` →
`tools/originals/fontes-007/auditoria-glifos.md` (exit 1 = há faltas).

- **Presentes em todos os 12:** pt-BR maiúsc./minúsc. (`ÁÀÂÃÉÊÍÓÔÕÚÜÇ` +
  minúsculas), `ª º`, DE `ß ẞ Ä Ö Ü ä ö ü`, sinais `– — ‘’ “” • × · « » ÷ ± ² ³ § ¶ …`,
  dígitos e `, % / : ;`. As frases `INSURGÊNCIA`, `CANALIZAÇÃO`, `MONOPÓLIO` e
  a longa `INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO · SINCRONIA — 0123456789`
  passam no cmap dos 12. Nenhuma falta de `ª/º/ẞ` — o bloqueio temido em
  010/011/012 **não** se materializou nesses caracteres.
- **Ausentes (9 de 12):** as setas `↑ ↓ ← →` (U+2191/2193/2190/2192) faltam em
  Noto Sans (×4), Oswald (×3) e Atkinson (×2) — registradas como
  **[NV/bloqueio de subset-fallback]** nesses arquivos. Presentes só em Anton
  e Noto Sans Mono (×2). Consequência prática (coerente com 011 §4.3 e
  019–021): seta em texto de HUD vira **ícone-imagem** ou usa família com o
  glifo; nunca depender de fallback silencioso **[NV]**. A frase-teste com
  seta `… 5,0 → 0,0` falha no cmap dessas 9 fontes (passa em Anton/Mono).
- **Mono tabular [EV local]:** dígitos `0–9` com largura de avanço constante
  no `hmtx` — 600 nas duas instâncias do Noto Sans Mono (critério extra do
  012 §4.3 cumprido). Noto Sans também tem dígitos de largura constante por
  peso (572; 578 no ExtraBold); Oswald/Anton/Atkinson variam.
- Presença no cmap ≠ desenho correto: a conferência visual do desenho de
  cada glifo segue **[NV]** (amostras pendentes, §2).

## 6. Licença e orçamento

- OFL-1.1 nas 5 famílias; `OFL.txt` de cada família copiado do raw
  `ofl/<fam>/OFL.txt` para sua subpasta **[EV local]** (hashes no fragmento).
  Nenhum dos 5 OFLs especifica *Reserved Font Name* após a linha de
  copyright **[EV local — grep]**; copyrights: Noto Project Authors (Sans e
  Mono), Oswald Project Authors, Anton Project Authors, Atkinson
  Hyperlegible Next Project Authors.
- **Orçamento estourado — desvio registrado, sem subset:** a família Noto Sans
  soma 2.591.744 bytes (2,47 MiB) nos 4 pesos, acima do teto de 2 MB no cliente
  citado do 010 §4.1; o conjunto dos 12 TTFs soma 3.936.872 bytes (3,75 MiB).
  Como 010–012 vedam subset antes da prova de fallback **[NV]**, nenhum subset
  foi aplicado; resolver = decisão posterior (subset provado, menos pesos em
  pacote de módulo, ou teto revisto com justificativa no manifesto).
- Fragmento de manifesto gerado (17 entradas: 12 TTFs + 5 OFLs, hashes reais,
  `licenca_spdx=OFL-1.1`, `fonte_url` = URL raw de cada origem):
  `tools/originals/manifest-fragments/007-010-012.json`, schema de
  `manifest-fragments/003.json`. **Não mesclado** em `assets/manifest.json`
  (instrução desta execução); o merge é do integrador — até lá o gate
  `check_asset_manifest.py` reprova os binários como órfãos (e já reprovava
  por órfãos de produtores paralelos) **[EV local: REPROVADO, entradas=1]**.

## 7. Veredito da perna de fontes

**Estáticos completos por peso, sem subset, são o formato aprovado para
010–024 consumir** — loader aceita `.ttf` **[EV]**, arquivos/pesos conferidos
localmente **[EV]**, cobertura pt-BR+DE da bateria completa nos 12 **[EV no
cmap]**, com a única falta sendo setas em 9/12 (ícone-imagem ou Mono/Anton).
Variável/TTC/fallback em engine, desenho visual dos glifos, smoke no cliente
e orçamento (2,47 MiB só de Noto Sans) permanecem **[NV]/pendência registrada**
acima — não mascarados. A perna de textura/KTX2 do 007 fica **[NV]** para o
executor de texturas.
