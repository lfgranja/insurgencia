# 250 — Press kit completo (fact sheet, logos, hero, screenshots, template MIT)

| Campo | Valor |
|---|---|
| ID / arquivo | 250__press-kit-completo |
| Asset (pt-BR) | Press kit público: fact sheet, logos, key art, screenshots, créditos |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo), 183 (key art), 220 (capturas), 240 (masters), 242 (Library Hero) |
| Bloqueia | 254; uso por imprensa/criadores (externo) |
| Impacto no jogador | identidade (material que terceiros republicam sem distorcer a marca) |
| Esforço estimado | M — texto (fact sheet) + montar ZIP/página com template |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Pacote único e republicável (imprensa, criadores, ligas): o que é o jogo em 1 página,
logos corretos, key art limpa e screenshots reais — sem ninguém precisar recortar de
loja nem inventar descrição. Inclui template de página estática `presskit.html`.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** textos-fato travados (premissa: 5v5 materialista decolonial, vitória =
  Autogestão na Ilha Central; sem magia/herói solo — GDD); logos só de 002/240.
- **EXCLUDES:** afirmação sem fonte (preço/data/plataforma [NV] até decisão do
  projeto); screenshot que não seja gameplay; arte de IA com texto; logo redesenhado.

## 3. Entregáveis (lista fechada)

1. `presskit/fact-sheet.pdf` + `fact-sheet.png` (1 pág.: título, premissa, 6 fatos, gêneros, plataformas/licença FOSS, canais, contato).
2. `presskit/logo/` — cor/mono/reverso SVG+PNG (de 240), símbolo isolado.
3. `presskit/key-art/` — key art limpa 3840 (de 183/240) + Library Hero 3840×1240 (de 242).
4. `presskit/screenshots/` — 8+ screenshots de 220 rotulados (PT/EN) + `credits.txt` completo (OFL/CC BY/ISC da síntese §7).
5. `presskit/index.html` gerado por **`presskit.html` (template verificado MIT)** com zip de download.
6. `presskit.zip` + `presskit-fact-sheet-fonte.md` (texto-fonte editável).

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Template | `pixelnest/presskit.html` — reimplementação de presskit() como gerador estático; **licença MIT** (spdx_id MIT via API do repo) | [EV] https://github.com/pixelnest/presskit.html (verificado 12/12/2026) |
| Não usar | presskit() legado em PHP sob GPL — é outro projeto/licença | distinção do projeto (§10) |
| Hero incluso | 3840×1240 PNG sem texto (= Library Hero) | [EV] https://partner.steamgames.com/doc/store/assets/libraryassets |
| Fact sheet | PDF + PNG 1 pág. | projeto (§10) |

Preço, data de lançamento, ESRB/classificação e plataformas comerciais: [NV] até
decisão SWE/projeto — escrever "a anunciar" em vez de inventar.

## 5. Caminho de produção

1. Congelar texto-fonte (fact sheet) e créditos a partir de 240 + manifesto de licenças.
2. Copiar logos/key art/screenshots de 240/242/220 (sem recompressão destrutiva; guardar masters).
3. Gerar página com presskit.html (MIT) + ZIP; revisar HTML em tema claro/escuro.
4. Publicar junto do site (252) e linkar do repo (245).

## 6. Licença e proveniência (ação obrigatória)

- Template MIT: manter aviso MIT no gerador/página (texto integral em `LICENSES/`).
- `credits.txt`: cada fonte externa com crédito exato (fontes OFL com texto junto; ícones CC BY por arquivo — síntese §7.2).
- Cessão FOSS de 183 arquivada; snapshot datado da licença do repo presskit.html.

## 7. Acessibilidade e localização

- Fact sheet PT-BR + EN (mesmo conteúdo); glossário (MOBA etc.) na 1ª ocorrência.
- Alt-text em todas as imagens da página; HTML semântico (headings, landmarks).
- PDF com texto selecionável (não só imagem); contraste ≥4,5:1 nos textos.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ZIP abre, contém fact sheet PDF+PNG, logos 3 modos, key art, ≥8 screenshots, credits.
- [ ] Página gera e renderiza sem erro; links internos conferidos.
- [ ] Nenhum fato [NV] publicado como fato (preço/data/plataforma = "a anunciar").
- [ ] Créditos batem com o manifesto (§11) arquivo a arquivo.

## 9. Riscos, alternativas e pendências [NV]

- Preço/data/classificação/plataformas: [NV] decisão do projeto.
- Template MIT verificado na API do repo em 12/12/2026; re-snapshotar antes de publicar.
- Press kit desatualizado é pior que ausente: dono+data de revisão no fact sheet.
