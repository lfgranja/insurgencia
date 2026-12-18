# 178 — Cartazes da Comuna: templates e estados

| Campo | Valor |
|---|---|
| ID / arquivo | 178__cartazes-comuna-templates-estados |
| Asset (pt-BR) | Templates de cartazes da Comuna (lambe, panfleto, faixa-mini) em 3 estados de desgaste |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | 001–002 (direção de arte/marca travada); fontes OFL do bloco 010–024; 170–177 (texturas/decals de desgaste) |
| Bloqueia (IDs) | 182 (murais reaproveitam lettering); 185 (close de cartaz); VFX de Propaganda (folhas-mesh) |
| Impacto no jogador | legibilidade de gameplay / identidade — o cartaz é a assinatura visível da Propaganda |
| Esforço estimado | M — 2 templates-base × formatos × 3 estados; o kit de desgaste é único e reutilizável |
| Estado no repo hoje | ausente (só `assets/fonts/NotoSans-Regular.ttf` OFL existe; cliente 100% procedural) |

## 1. Objetivo e papel no jogo

Cartazes colados nas ilhas são o vestígio material da tentativa de conversão: o jogador lê *quem*
tentou falar com a ilha, confirma o estado narrativo da parede e localiza o painel de propaganda.
Ligações: habilidade Propaganda do Intelectual (W) — conversão de Súditos em 120 ticks e reversão
em 90 ticks no protótipo da síntese §4/§8.2; ciclo de coleta/preparação do loop de 30 s (GDD §7.1);
tom materialista sem heroísmo (GDD §5.3) e narrativa ambiental contada pelo estado das ilhas
(GDD §5.4). Sem este asset: fallback greybox = plano colorido sem texto (o §13.2 do GDD permite
greybox no MVP, mas a Propaganda perde sua leitura diedética — o jogador não distingue "chamado"
de "assembleia").

## 2. Direção (visual/sonora/de conteúdo)

Síntese §8.2 + GDD §13.3 [HIPÓTESE de paleta]: Comuna = quente/manual/sobreposto; terracota e
ocre sobre papel dessaturado p/ a paleta (síntese §8). Lettering em Anton (display) + Archivo/
Archivo Black (apoio). Formato invertido: título curto em caixa-alta, corpo em caixa sentence-case
legível a 3–5 m in-world [HIPÓTESE a validar em engine].

**LOCKS:** ids de campo SVG (abaixo) nunca renomear; paleta quente Comuna; texto sempre `<text>`
vivo no SVG-fonte; grupo/ação coletiva nos pictogramas (nunca líder único — GDD §5.1/§13.5);
mesmo kit de desgaste nos 3 estados.
**EXCLUDES:** texto ou logo gerado por IA; marca real; artista vivo como referência de estilo;
magia/aura; estereótipo étnico/religioso/de gênero; "pornografia da pobreza" (GDD §13.5);
herói solitário.

### Prompt-brief completo — rascunho de imagem SEM texto (único uso de IA permitido)

> **ROLE/PURPOSE:** rascunho de pictograma de apoio p/ template de cartaz da Comuna em Insurgência
> (jogo FOSS low-poly, Bevy).
> **SUBJECT:** dois ou três trabalhadores genéricos colando cartaz em parede de vila, gesto
> coletivo, ferramentas de ofício visíveis (rolo de cola, pilha de papéis).
> **VIEW:** três-quartos, câmera baixa de pedestre (~1,6 m), parede ao fundo ocupando o quadro.
> **ART DIRECTION:** low-poly facetado, paleta quente dessaturada (terracota, ocre, papel
> envelhecido), luz difusa de fim de tarde, bordas limpas, sem fotorealismo.
> **GAME-SCALE READ:** silhueta legível a 32 px; gesto de colar reconhecível a 5 m in-world.
> **TECHNICAL OUTPUT:** 3:4 vertical, fundo opaco, sem moldura de mockup.
> **LOCKS:** paleta acima, ≥2 figuras, nenhum rosto individualizado em destaque.
> **EXCLUDE:** **texto, letras, palavras, logo, marca d'água, assinatura**, arco de luz/magia,
> moldura de pôster, objeto duplicado cortado na borda.

O rascunho entra como camada-raster de apoio no SVG; todo lettering é feito depois, à mão, nos
campos nomeados. Rascunho de IA **não** é o entregável final sem repintura/normalização (§5).

## 3. Entregáveis (lista fechada)

SVG-fonte Inkscape (texto vivo; camada `campo_*`) + PNG 2× embarcado em Bevy + `alt_text` no
manifesto. Estados: **E1 intacta · E2 disputada** (vinco + umidade + rasgo de canto + fita de
reparo) · **E3 libertada-reconquistada** (E2 + sobre-colagem parcial da Corporação no canto +
carimbo de assembleia por cima). Kit de desgaste único em Krita (vinco, umidade, rasgo, fita),
síntese §8.2.

| # | Peça (id) | Formato físico | Export embarcado | Campos de texto editáveis (SVG `<text id=…>`) | Estado |
|---|---|---|---|---|---|
| 1 | COM-1 "chamado" | lambe A3 (297×420 mm) | PNG 1024×1448 | `campo_com1_titulo` (Anton, caixa-alta), `campo_com1_subtitulo` (Archivo), `campo_com1_corpo_1..3`, `campo_com1_data_local`, `campo_com1_rodape` | E1, E2, E3 |
| 2 | COM-1 "chamado" | lambe A2 (420×594 mm) | PNG 1024×1448 (mesmo regime; ver §4) | mesmos ids de COM-1 | E1, E2, E3 |
| 3 | COM-2 "assembleia" | lambe A3/A2 | PNG 1024×1448 | `campo_com2_titulo`, `campo_com2_pauta_1..3`, `campo_com2_data_local`, `campo_com2_rodape` | E1, E2, E3 |
| 4 | COM-1P panfleto | A4 (210×297 mm), verso simples | PNG 1024×1448 | título/sub/corpo como COM-1 + `campo_panfleto_instrucao` | E1, E2 |
| 5 | COM-F faixa-mini | faixa 4:1 (2,4×0,6 m [HIPÓTESE]) | PNG 2048×512 | `campo_faixa_texto_unico` (Anton, 1 linha) | E1, E3 |
| 6 | COM-X sobre-colagem | camada E3 (retângulo parcial) | PNG 512×1448 recortável | `campo_sobre_carimbo` ("assembleia" carimbado) | só E3 |

`alt_text` por peça (manifesto, pt-BR; mesma frase vai ao log/HUD — síntese §8.2):

- COM-1 E1: "Cartaz da Comuna, título «chamado» [texto final entre aspas após revisão]; papel
  limpo colado na parede." — demais estados trocam só o trecho de estado: E2 "…com vinco, mancha
  de umidade e rasgo no canto inferior, preso com fita."; E3 "…sobre aviso rasgado da Corporação,
  com carimbo de assembleia."
- COM-2: "Cartaz da Comuna «assembleia», com pauta em três linhas e data/local no rodapé."
- COM-1P: "Panfleto A4 da Comuna em papel pautado simples, título e instrução curta."
- COM-F: "Faixa horizontal da Comuna com uma única frase de chamado, sem outros elementos."

Textos literais finais pendem de revisão de tom (GDD §5.3/§5.5: curtos, materiais, sem épico) —
o briefing fixa os **campos**, não o redação final.

## 4. Especificações técnicas

- Fonte de autoria: SVG Inkscape com `<text>` vivo e ids `campo_*` estáveis; **runtime Bevy
  0.20.1 = PNG rasterizado offline** (sem loader SVG na 0.20.1 pinada — síntese §0.3/§7) [EV local:
  síntese]. PNG 2× sobre a bitola A3/A2/A4 → 1024×1448 (síntese §8.2) [EV local: síntese];
  faixa 2048×512.
- Plane fino no mundo (não `ForwardDecal` no MVP — síntese §8.1); textura ≤2048² (GDD §14.1);
  sRGB para corvária/cartaz. Tamanho físico in-world [HIPÓTESE]: lambe sobre parede a 2,2 m do
  chão; panfleto na mão de Súdito-propagandista reaproveita a mesma textura.
- Nomes impõem ASCII estável, sem espaços (síntese §11/§2.1). Manifesto §11 da síntese por arquivo.
- Fontes OFL p/ lettering (ver §6); pesos estáticos completos vendorizados, OFL.txt junto.

## 5. Caminho de produção

1. Travar direção de arte (001–002) e vendorizar Anton/Archivo OFL com auditoria de glifos pt-BR
   (string-teste da síntese §7.1: `ÁÀÂÃÉÊÍÓÔÕÚÇ…ª º ß ẞ – — ‘’“”•×↑↓←→` + `INSURGÊNCIA`) — [NV]
   até executar a auditoria.
2. Rascunho de pictograma por IA (§2) **sem texto/logo** → repintura em Krita, normalização
   determinística (skill `create-game-assets`: inspecionar em escala nativa, nunca confiar em
   grade/alpha gerados).
3. Montar templates no Inkscape: camadas `fundo / pictograma / campo_* / desgaste_E1..E3`;
   texto digitado à mão nos campos nomeados.
4. Kit de desgaste em Krita (.kra fora do pacote, síntese §11.1): pincéis de vinco/umidade/
   rasgo/fita reutilizados nos 3 estados e nos IDs 179–180.
5. Exportar PNG 2×; registrar manifesto **antes** do `git add` (síntese §11.2 passo 1–3); smoke
   no cliente minimizado (`--minimizado`, obrigatório p/ agentes — AGENTS.md do repo).
- Greybox provisório: plano terracota sem texto até o passo 3. Moodboard WPA: ver §6 (só interno).

## 6. Licença e proveniência (ação obrigatória)

- **Inkscape** — arquivos feitos no programa pertencem ao criador; o autor escolhe a licença da
  obra **[EV]** https://inkscape.org/about/license/ (EN) e pt-BR
  https://inkscape.org/pt-br/sobre/licenciamento/ ("Todos os arquivos… são trabalhos de
  propriedade dos criadores"). Programa sob GPL [EV, mesma URL].
- **Krita** — programa sob GNU GPL v3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING
  e "free software" **[EV]** https://www.krita.org/en/features/ ; a saída é obra do autor sob a
  licença que ele escolher (cláusula de output da GPLv3, §2, na mesma URL do COPYING).
- **Fontes OFL por família** (repo `google/fonts`, campo `license: "OFL"`) **[EV 12/12/2026]**:
  Anton https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb ·
  Archivo https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb ·
  Archivo Black https://raw.githubusercontent.com/google/fonts/main/ofl/archivoblack/METADATA.pb .
  Bebas Neue também é OFL **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb
  (atualiza o [NV] da síntese §8.2 — licença resolvida; auditoria de glifos segue [NV]).
  FAQ Google Fonts: fonte mais comum é a SIL OFL, uso comercial permitido **[EV]**
  https://fonts.google.com/faq — mas vale sempre o OFL.txt da família vendorizada.
- **WPA/Commons (só moodboard interno):** cartazes WPA estão em Commons como PD por arquivo —
  categoria expõe `PD US WPA` (5.862 arquivos) e `PD-Art (PD-USGov-WPA)` (532) **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ; domínio público de
  obra federal EUA com ressalva a contratados **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Copyright_rules_by_territory/United_States e
  https://commons.wikimedia.org/wiki/Template:PD-USGov . Política Commons: licença indicada na
  página de cada arquivo **[EV]** https://commons.wikimedia.org/wiki/Commons:Licensing .
  **Uso proibido:** embutir textura WPA no jogo sem contexto/edição (síntese §8.2).
- Manifesto (síntese §11): `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor,
  data_aquisicao, sha256, bytes, restricoes, tecnico{…}, verificacao{…}` + snapshot datado das
  licenças em `LICENSES/`. CC BY-SA/NC/ND = fora do pacote (síntese §0.4).

## 7. Acessibilidade e localização

- Informação do cartaz **nunca só na parede**: `alt_text` idêntico no log/HUD quando o jogador
  interage (foco ≤2 m, prompt F — síntese §7.3). Legendas-modelo §5.2 da síntese.
- Contraste texto/fundo ≥4,5:1 (WCAG 2.2 citado na síntese §7.3); corpo mínimo legível a 200%
  de escala de UI (`RemSize`); estado lido por forma (rasgo/fita/carimbo), nunca só por matiz —
  daltonismo troca paleta, formas ficam (síntese §7.3).
- pt-BR com glifos auditados (§5); termos estrangeiros glossados na 1ª ocorrência no material
  final ("lambe-lambe (cartaz colado em parede pública)" na primeira menção em docs/press kit).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada SVG abre com `<text>` vivo nos ids `campo_*` listados; nenhum texto em path ou raster.
- [ ] Nenhum PNG exportado contém texto gerado por IA (revisão visual + comparação com o SVG).
- [ ] PNGs nas dimensões do §3; sRGB; ≤2048²; hash registrado no manifesto antes do commit.
- [ ] Anton/Archivo vendorizados como TTF estático + `OFL.txt` + copyright junto; auditoria de
      glifos pt-BR executada e arquivada (ou asset retém estado `planejado`).
- [ ] `alt_text` presente p/ cada arquivo nos 3 estados; frase idêntica no log/HUD em smoke.
- [ ] Screenshot in-engine minimizado: cartaz legível a 3 m e 5 m; E2/E3 distinguíveis por forma.
- [ ] Nenhuma textura WPA/Commons dentro de `assets/` (moodboard fica fora do pacote).

## 9. Riscos, alternativas e pendências [NV]

- Glyph audit pt-BR/DE das famílias OFL: **[NV]** (síntese §13 item 5) — Bebas segue como
  reserva só após auditoria, apesar da licença OFL já verificada.
- API exata de sampler/repeat de textura na Bevy 0.20.1: **[NV]** (síntese §8.1) — spike antes
  de travar UV do plane.
- Âncora do sim divergente (síntese §0.1): constantes de Propaganda podem mudar; templates não
  dependem de números, só dos nomes de campo.
- Alternativa se lettering manual ficar lento: manter COM-1 como único template P0 e adiar
  COM-2/F para P1.
