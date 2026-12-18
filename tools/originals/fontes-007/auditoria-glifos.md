# Auditoria de glifos — fontes 007/010/011/012

> Gerado por `tools/originals/fontes-007/audit_glyphs.py` (fontTools `getBestCmap()`).
> Presença no `cmap` ≠ desenho correto conferido visualmente; a inspeção visual
> (amostras 18/26/36/72 px) segue pendente nos briefings 010–012 — **[NV]**.
> Ausência em qualquer fonte = **[NV/bloqueio de subset-fallback]**: não subsetar
> nem depender de fallback do Bevy 0.20.1 **[NV]** para esse caractere naquela família.

## Fontes auditadas

| Arquivo | name 1/2 (família/estilo) | name 4 (completo) | name 6 (PostScript) | OS/2 wght | glifos cmap | variável? |
|---|---|---|---|---|---|---|
| `assets/fonts/noto-sans/NotoSans-Regular.ttf` | Noto Sans / Regular | Noto Sans Regular | NotoSans-Regular | 400 | 3094 | não |
| `assets/fonts/noto-sans/NotoSans-SemiBold.ttf` | Noto Sans SemiBold / Regular | Noto Sans SemiBold | NotoSans-SemiBold | 600 | 3094 | não |
| `assets/fonts/noto-sans/NotoSans-Bold.ttf` | Noto Sans / Bold | Noto Sans Bold | NotoSans-Bold | 700 | 3094 | não |
| `assets/fonts/noto-sans/NotoSans-ExtraBold.ttf` | Noto Sans ExtraBold / Regular | Noto Sans ExtraBold | NotoSans-ExtraBold | 800 | 3094 | não |
| `assets/fonts/oswald/Oswald-Medium.ttf` | Oswald Medium / Regular | Oswald Medium | Oswald-Medium | 500 | 850 | não |
| `assets/fonts/oswald/Oswald-SemiBold.ttf` | Oswald SemiBold / Regular | Oswald SemiBold | Oswald-SemiBold | 600 | 850 | não |
| `assets/fonts/oswald/Oswald-Bold.ttf` | Oswald / Bold | Oswald Bold | Oswald-Bold | 700 | 850 | não |
| `assets/fonts/anton/Anton-Regular.ttf` | Anton / Regular | Anton Regular | Anton-Regular | 400 | 978 | não |
| `assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf` | Noto Sans Mono / Regular | Noto Sans Mono Regular | NotoSansMono-Regular | 400 | 3490 | não |
| `assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf` | Noto Sans Mono / Bold | Noto Sans Mono Bold | NotoSansMono-Bold | 700 | 3490 | não |
| `assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf` | Atkinson Hyperlegible Next / Regular | Atkinson Hyperlegible Next Regular | AtkinsonHyperlegibleNext-Regular | 400 | 362 | não |
| `assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf` | Atkinson Hyperlegible Next / Bold | Atkinson Hyperlegible Next Bold | AtkinsonHyperlegibleNext-Bold | 700 | 362 | não |

## Tabela caractere × fonte

| Caractere (U+…) | NotoSans-Regular.ttf | NotoSans-SemiBold.ttf | NotoSans-Bold.ttf | NotoSans-ExtraBold.ttf | Oswald-Medium.ttf | Oswald-SemiBold.ttf | Oswald-Bold.ttf | Anton-Regular.ttf | NotoSansMono-Regular.ttf | NotoSansMono-Bold.ttf | AtkinsonHyperlegibleNext-Regular.ttf | AtkinsonHyperlegibleNext-Bold.ttf |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `Á` (U+00C1) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `À` (U+00C0) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Â` (U+00C2) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ã` (U+00C3) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `É` (U+00C9) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ê` (U+00CA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Í` (U+00CD) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ó` (U+00D3) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ô` (U+00D4) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Õ` (U+00D5) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ú` (U+00DA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ü` (U+00DC) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ç` (U+00C7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `á` (U+00E1) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `à` (U+00E0) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `â` (U+00E2) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ã` (U+00E3) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `é` (U+00E9) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ê` (U+00EA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `í` (U+00ED) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ó` (U+00F3) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ô` (U+00F4) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `õ` (U+00F5) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ú` (U+00FA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ü` (U+00FC) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ç` (U+00E7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ª` (U+00AA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `º` (U+00BA) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ß` (U+00DF) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ẞ` (U+1E9E) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ä` (U+00C4) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `Ö` (U+00D6) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ä` (U+00E4) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ö` (U+00F6) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `–` (U+2013) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `—` (U+2014) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `‘` (U+2018) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `’` (U+2019) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `“` (U+201C) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `”` (U+201D) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `•` (U+2022) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `×` (U+00D7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `↑` (U+2191) | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✓ | ✓ | ✓ | ✗ AUSENTE | ✗ AUSENTE |
| `↓` (U+2193) | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✓ | ✓ | ✓ | ✗ AUSENTE | ✗ AUSENTE |
| `←` (U+2190) | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✓ | ✓ | ✓ | ✗ AUSENTE | ✗ AUSENTE |
| `→` (U+2192) | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✓ | ✓ | ✓ | ✗ AUSENTE | ✗ AUSENTE |
| `·` (U+00B7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `«` (U+00AB) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `»` (U+00BB) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `÷` (U+00F7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `±` (U+00B1) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `²` (U+00B2) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `³` (U+00B3) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `§` (U+00A7) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `¶` (U+00B6) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `…` (U+2026) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `0` (U+0030) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `1` (U+0031) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `2` (U+0032) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `3` (U+0033) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `4` (U+0034) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `5` (U+0035) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `6` (U+0036) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `7` (U+0037) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `8` (U+0038) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `9` (U+0039) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `,` (U+002C) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `%` (U+0025) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `/` (U+002F) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `:` (U+003A) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `;` (U+003B) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

## Frases-teste (todos os caracteres presentes no cmap?)

| Frase | NotoSans-Regular.ttf | NotoSans-SemiBold.ttf | NotoSans-Bold.ttf | NotoSans-ExtraBold.ttf | Oswald-Medium.ttf | Oswald-SemiBold.ttf | Oswald-Bold.ttf | Anton-Regular.ttf | NotoSansMono-Regular.ttf | NotoSansMono-Bold.ttf | AtkinsonHyperlegibleNext-Regular.ttf | AtkinsonHyperlegibleNext-Bold.ttf |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `INSURGÊNCIA` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `CANALIZAÇÃO` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `MONOPÓLIO` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO · SINCRONIA — 0123456789` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ILHA CENTRAL · SINCRONIA 2/3 · 5,0 → 0,0` | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✗ AUSENTE | ✓ | ✓ | ✓ | ✗ AUSENTE | ✗ AUSENTE |
| `OURO 100 · TEMPO 0,5s` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `I l 1 · O 0 · rn m` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

## Faltas (sem mascarar)

- `NotoSans-Regular.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `NotoSans-SemiBold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `NotoSans-Bold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `NotoSans-ExtraBold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `Oswald-Medium.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `Oswald-SemiBold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `Oswald-Bold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `Anton-Regular.ttf`: nenhum caractere da bateria ausente no cmap.
- `NotoSansMono-Regular.ttf`: nenhum caractere da bateria ausente no cmap.
- `NotoSansMono-Bold.ttf`: nenhum caractere da bateria ausente no cmap.
- `AtkinsonHyperlegibleNext-Regular.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.
- `AtkinsonHyperlegibleNext-Bold.ttf`: AUSENTE `↑` U+2191, `↓` U+2193, `←` U+2190, `→` U+2192 — **[NV/bloqueio de subset-fallback]** para esses caracteres nesta família.

## Largura de avanço dos dígitos (critério extra Mono — 012 §4.3)

| Arquivo | larguras distintas de `0-9` no `hmtx` | tabular? |
|---|---|---|
| `NotoSans-Regular.ttf` | [572] | sim (constante) |
| `NotoSans-SemiBold.ttf` | [572] | sim (constante) |
| `NotoSans-Bold.ttf` | [572] | sim (constante) |
| `NotoSans-ExtraBold.ttf` | [578] | sim (constante) |
| `Oswald-Medium.ttf` | [382, 413, 493, 496, 497, 504, 510, 521, 534] | não/varia |
| `Oswald-SemiBold.ttf` | [384, 428, 502, 506, 515, 516, 530, 531, 543] | não/varia |
| `Oswald-Bold.ttf` | [385, 439, 509, 514, 521, 524, 538, 550] | não/varia |
| `Anton-Regular.ttf` | [677, 1012] | não/varia |
| `NotoSansMono-Regular.ttf` | [600] | sim (constante) |
| `NotoSansMono-Bold.ttf` | [600] | sim (constante) |
| `AtkinsonHyperlegibleNext-Regular.ttf` | [407, 510, 548, 576, 588, 595, 598, 614, 615, 648] | não/varia |
| `AtkinsonHyperlegibleNext-Bold.ttf` | [440, 537, 571, 579, 600, 607, 624, 626, 659] | não/varia |
