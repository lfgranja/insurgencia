# 187 — Arte de tela-título e loading

| Campo | Valor |
|---|---|
| ID / arquivo | 187__arte-tela-titulo-loading |
| Asset (pt-BR) | Fundos de tela-título e de loading (derivados da key art/concepts, sem texto queimado) |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | **183** (key art hero); 184 (concepts p/ loading); marca/lockup 001–002; fontes 010–024 |
| Bloqueia (IDs) | telas 207–218 (Título/Embarque/Pause); 188 (herda os crops, não este ID) |
| Impacto no jogador | identidade / primeira impressão; loading legível sem bloquear leitura de regra |
| Esforço estimado | S — crops/grades sobre o 183/184 + lockup vetorial; sem pintura nova se o 183 atrasar |
| Estado no repo hoje | ausente (sem tela-título; HUD de texto puro) |

## 1. Objetivo e papel no jogo

Fundo da tela-título (loop in-engine ao vivo é a meta da síntese §9; este ID entrega o **fundo
estático** de fallback/loja e a arte de loading). A composição abaixo da key art (183) reserva
área limpa p/ o lockup "INSURGÊNCIA" em camada UI; loading reutiliza concepts do 184 por rota
com barra/dica em UI real (nunca pintada). Ligações GDD: §5.3 tom sóbrio; §13.1 recusa estética
épica (titulo é tipografia, não brasão). Sem este asset: fundo preto/frame in-engine puro —
aceitável no MVP, mas sem identidade na primeira tela.

## 2. Direção (visual/sonora/de conteúdo)

Crops do 183 com grade de segurança: título no terço inferior limpo (lockup Anton/Oswald
**vetorial**, 001–002), menu à esquerda em painel UI (tokens 200–206) — a arte nunca traz botão
nem texto. Loading: concept da rota de destino em 16:9 com vinheta inferior p/ barra; dica de
regra é texto UI pt-BR (não parte da imagem). Paletas herdadas (§13.3).

**LOCKS:** zero texto/logo queimado no PNG; zona de lockup livre no crop-título; mesma grade
p/ os 5 loadings.
**EXCLUDES:** lettering por IA; "pressione start" fantasia; personagem em destaque central
(identidade é nas ilhas, GDD §5.4); marca real.

### Prompt-brief completo — só se faltar um fundo (rascunho SEM texto)

> **ROLE/PURPOSE:** rascunho de fundo de tela-título (alternativa ao crop do 183).
> **SUBJECT:** ilha central de gesso vista de longe com pontes para três ilhas menores, grupos
> minúsculos em tarefa, céu amplo limpo no terço inferior.
> **VIEW:** wide distante, horizonte alto, muito céu vazio embaixo p/ lockup.
> **ART DIRECTION:** low-poly facetado, paleta neutra de gesso + terracota/grafite distantes,
> luz difusa.
> **GAME-SCALE READ:** silhueta central legível a 1920×1080 e em miniatura de janela.
> **TECHNICAL OUTPUT:** 16:9 opaco.
> **LOCKS:** terço inferior vazio, nenhum texto.
> **EXCLUDE:** **texto, logo, letras, marca d'água**, herói em destaque, letreiro, moldura.

## 3. Entregáveis (lista fechada)

| # | Peça | Export | Uso | `alt_text` |
|---|---|---|---|---|
| 1 | Fundo título | PNG 1920×1080 (crop do 183 §3.2) | tela-título atrás do lockup UI | "Fundo da tela-título: arquipélago das três rotas convergindo à ilha central, com área limpa no rodapé para o título do jogo." |
| 2 | Fundo título escuro (transparência de menu) | PNG 1920×1080 + A8 derivado | leitura do menu sobre a arte | "O mesmo fundo, escurecido na metade inferior para leitura dos botões do menu." |
| 3–7 | Fundos loading ×5 | PNG 1920×1080 (concepts 184) | loading por rota (Floresta/Montanha/Cidade/Industrial/Delta) | por rota, modelo: "Fundo de carregamento da Floresta: aqueduto restaurado e grupo de trabalhadores; a barra de progresso e a dica aparecem como texto por cima." |
| 8 | Lockup título (camada UI) | SVG-fonte + PNG 2048 larg. c/ alpha | sobre o fundo 1/2 | — (é texto UI real; `alt_text` do botão/título, não da imagem) |

Nenhum PNG deste ID contém a palavra INSURGÊNCIA — ela é o item 8 (vetorial) ou texto Bevy.

## 4. Especificações técnicas

PNG sRGB; fontes do lockup vendorizadas como TTF estático (token 010–024), OFL.txt junto;
SVG só autoria (0.20.1 sem loader SVG — síntese §0.3) [EV local: síntese]. Zona segura: lockup
dentro da faixa inferior 25% e margem de 5% lateral (validar a 200% de escala de UI —
`RemSize`, síntese §7.3).

## 5. Caminho de produção

1. Receber o mestre 183 (ou, se atrasar, frame in-engine da Ilha Central como fundo provisório
   registrado como greybox).
2. Cortes com grade (Inkscape: guias de zona segura nomeadas `guia_lockup`, `guia_menu`).
3. Lockup vetorial a partir da marca 001–002 (Anton p/ título; Bebas só com auditoria de glifos
   [NV] — ver §6).
4. Loading: crops do 184 + vinheta em camada separada.
5. Manifesto; smoke minimizado nas telas (com o bloco 207–218 quando existir).

## 6. Licença e proveniência (ação obrigatória)

- Arte-base: **183** (cessão FOSS própria daquele ID) — este ID só deriva crops; nenhuma licença
  nova nasce aqui. Concepts-base: **184** (idem).
- **Inkscape** (grades/lockup): obra do criador **[EV]** https://inkscape.org/about/license/ ·
  pt-BR https://inkscape.org/pt-br/sobre/licenciamento/ .
- **Fontes do lockup**: Anton OFL **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb · Oswald OFL **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb · Archivo **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb . **Bebas Neue é
  OFL** **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb
  (licença verificada ao vivo em 12/12/2026 — atualiza o [NV] da síntese §8.2 quanto à licença;
  cobertura de glifos pt-BR da Bebas segue **[NV]** e trava seu uso no título até auditar).
  FAQ Google Fonts **[EV]** https://fonts.google.com/faq .
- **WPA/Commons não entra** nem como fundo (moodboard interno apenas): PD por arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ·
  https://commons.wikimedia.org/wiki/Commons:Licensing .
- Manifesto §11: crops registrados como derivados (`fonte: 183#mestre`, novo hash).

## 7. Acessibilidade e localização

- Título do jogo é texto UI acessível (leitor de tela/foco), não pixel — o lockup PNG tem
  `alt` vazio decorativo quando o texto real está presente, e nunca substitui o rótulo.
- Contraste menu/fundo: variante escura (item 2) garante ≥4,5:1; foco visível não-obscurecido
  (síntese §7.3).
- Loading: dica/regra em texto real (legendas-modelo da síntese §5.2), nunca só na imagem.
- Lockup pt-BR "INSURGÊNCIA" com glifos auditados (Ç/Ê) antes de vendorizar.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 8 itens do §3 no manifesto; PNGs sem texto queimado (inspeção + diff vs. camadas).
- [ ] Lockup dentro da zona segura a 1080p e a 200% de escala; menu legível na variante escura.
- [ ] 5 loadings casam com a rota de destino (nome do arquivo = rota, conferido em partida teste).
- [ ] Screenshot minimizado da tela-título arquivado como referência de QA.

## 9. Riscos, alternativas e pendências [NV]

- Depende do 183 P0: se a encomenda atrasar, fundo = frame in-engine (síntese §9 loop ao vivo) —
  este ID entrega então só o lockup + locais de loading vazios [greybox].
- Bebas no título: proibida até auditoria de glifos **[NV]** (licença OFL já [EV]).
- Loop in-engine de título (207–218/220–228) pode aposentar o fundo estático — manter o crop
  como poster de fallback é decisão do bloco de telas.
