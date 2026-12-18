# 181 — Banners de facção em tecido

| Campo | Valor |
|---|---|
| ID / arquivo | 181__banners-faccoes-tecido |
| Asset (pt-BR) | Bandeiras/banners de facção em tecido (Comuna × Corporação) p/ mastros e Nós |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P1 |
| Depende de (IDs) | 001–002 (marca/símbolos); **178/179** (lettering/desgaste); malha de bandeira do bloco 040–051 |
| Bloqueia (IDs) | 183 (key art usa os banners); 187 (tela-título usa o mastro) |
| Impacto no jogador | identidade / imersão — dono da ilha lido à distância pela bandeira |
| Esforço estimado | M — 2 famílias × 3 estados de tecido; onda procedural herdada da malha 3D |
| Estado no repo hoje | ausente (nenhum tecido; bandeiras só descritas na síntese §3.6) |

## 1. Objetivo e papel no jogo

Bandeiras hasteadas nos mastros neutros e nos 3 Nós da Ilha Central (produção/comunicação/
segurança — síntese §1.5/§3.6): tecido enrolado = mastro neutro; desfraldada terracota = Comuna;
grafite+listra = Corporação. Leitura de território a distância e recompensa visual da conversão
(pulso de autogestão com "sino+bandeiras+papéis no mesmo tick" — síntese §4). Ligações GDD:
§5.4 (autogestão na Ilha Central), §13.3 paletas, §13.5 (sem heroificação — a bandeira marca
processo coletivo, não líder). Sem este asset: mastros nus; fallback greybox = plano colorido
liso (perde facção e estado de tecido).

## 2. Direção (visual/sonora/de conteúdo)

Síntese §3.6: mastro neutro (tecido enrolado) / bandeira Comuna (terracota, desfralda) /
bandeira Corporação (grafite+listra), 6 segmentos c/ pivô, onda procedural. Tecido
dessaturado p/ paleta do GDD §13.3 [HIPÓTESE]; estampa vetorial simples (2–3 cores), símbolo de
facção **geométrico original** (três ilhas+pontes→centro é da marca 001–002; aqui versão
simplificada p/ tecido, sem lettering). Costuras/fios como textura de apoio, não ruído.

**LOCKS:** cores de facção (terracota × grafite+listra); símbolo herdado da marca; enrolado =
neutro sempre sem símbolo visível.
**EXCLUDES:** texto/logo por IA (estampa nasce vetorial no Inkscape); marca real; heráldica
medieval/escudo de cavalaria; aura/brilho mágico; estereótipo.

### Prompt-brief completo — rascunho de textura SEM símbolos/texto

> **ROLE/PURPOSE:** rascunho de textura de tecido plano (material) p/ bandeira low-poly.
> **SUBJECT:** tecido de algodão estendido em varal, trama e costura de bainha visíveis, cor
> terracota uniforme / grafite uniforme (duas amostras separadas).
> **VIEW:** frontal ortográfica, tecido ocupando o quadro, luz difusa.
> **ART DIRECTION:** pintura digital simples, dessaturada, sem fotorealismo; quedas suaves.
> **GAME-SCALE READ:** trama legível como "tecido" a 3 m; cor de facção legível a 30 m.
> **TECHNICAL OUTPUT:** 1:1, tile-friendly nas bordas, opaco.
> **LOCKS:** cor uniforme por amostra, bainha na borda.
> **EXCLUDE:** **texto, letras, símbolos, logo, brasão, marca d'água**, pessoas, cenário,
> bandeira hasteada com mastro (a malha é do bloco 040–051).

## 3. Entregáveis (lista fechada)

Texturas PNG (sRGB) p/ a malha de 6 segmentos do bloco 040–051 + SVG-fonte da estampa. Estados
de tecido: **T1 novo** (cor cheia, bainha limpa) · **T2 gasto** (desbotado + remendo costurado +
mancha de umidade do kit 178) · **T3 enrolado** (neutro: tecido cru sem estampa, no mastro).

| # | Peça | Export | Campos/estampa | `alt_text` |
|---|---|---|---|---|
| 1 | Comuna T1 | PNG 1024×1024 | `estampa_simbolo_centro` + `estampa_faixa_inferior` (paths SVG) | "Bandeira da Comuna desfraldada, tecido terracota novo com símbolo geométrico ao centro." |
| 2 | Comuna T2 | PNG 1024×1024 | idem + remendo (camada `desgaste_remendo`) | "Bandeira da Comuna gasta, terracota desbotada com remendo costurado num canto." |
| 3 | Corporação T1 | PNG 1024×1024 | `estampa_listra_diagonal` + símbolo serial repetido 3× | "Bandeira da Corporação, tecido grafite novo com listra e três símbolos iguais em fileira." |
| 4 | Corporação T2 | PNG 1024×1024 | idem + desbotado | "Bandeira da Corporação gasta, grafite desbotado e bainha desfiada." |
| 5 | Neutro T3 (enrolado) | PNG 512×1024 | sem estampa | "Tecido cru enrolado num mastro sem bandeira: ilha ainda sem facção hasteada." |
| 6 | Painel dos Nós (faixa) | PNG 2048×512 | `campo_no_nome_1..3` (Produção/Comunicação/Segurança) — texto só no SVG | "Faixa de tecido sob os três Nós da Ilha Central, com os nomes dos Nós em três painéis." |

## 4. Especificações técnicas

PNG sRGB ≤1024² por face (teto 2048² do GDD §14.1); UV da malha 040–051 é contrato (estaque:
bainha nas 4 bordas, símbolo centrado no segmento 3–4); onda procedural por pivôs da malha, não
 baked na textura; SVG só autoria (0.20.1 sem loader SVG — síntese §0.3) [EV local: síntese].
Texto do painel dos Nós entra como `<text>` no SVG-fonte e rasteriza junto (nunca IA).

## 5. Caminho de produção

1. Rascunho de tecido por IA (§2) → repintura/normalização Krita (trama sem símbolo algum).
2. Estampa vetorial no Inkscape (símbolo simplificado da marca 001–002, paths próprios).
3. Desgaste T2 com o kit do 178 (atenuado: tecido desbota, não rasga papel).
4. Aplicar na malha 040–051; testar onda em engine minimizado (dobras não revelam símbolo
   invertido — espelho da UV conferido).
5. Manifesto + smoke. Greybox: cor lisa por facção.

## 6. Licença e proveniência (ação obrigatória)

- **Inkscape**: obra do criador sob licença por ele escolhida **[EV]**
  https://inkscape.org/about/license/ · pt-BR https://inkscape.org/pt-br/sobre/licenciamento/ .
- **Krita**: GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING · "free
  software" **[EV]** https://www.krita.org/en/features/ .
- **Fontes** (só o painel dos Nós usa texto): Archivo OFL **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb · Oswald OFL
  **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb · FAQ
  **[EV]** https://fonts.google.com/faq . Símbolo de facção é desenho próprio — sem fonte.
- **WPA só moodboard** p/ lettering histórico de faixa: categoria PD **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ; PD federal **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Copyright_rules_by_territory/United_States ;
  licença por arquivo **[EV]** https://commons.wikimedia.org/wiki/Commons:Licensing .
- Manifesto §11 da síntese; símbolo = `autoria original do projeto` com data/licença escolhida.

## 7. Acessibilidade e localização

- Facção nunca só pela cor: símbolo+listra (forma) redundam terracota/grafite (daltonismo).
- `alt_text` por peça; no mundo, o estado da ilha é confirmado pela placa ILHA-1 (180), não só
  pela bandeira.
- Sem texto na estampa principal (legibilidade a distância); nomes dos Nós com ≥4,5:1 a 200%.

## 8. QA — critérios de aceitação (checáveis)

- [ ] T1/T2/T3 × 2 facções + faixa dos Nós; UV confere na malha (símbolo não corta em segmento).
- [ ] Onda em engine: enrolado (T3) ↔ desfraldado sem vazamento de símbolo no verso espelhado.
- [ ] Zero símbolo/texto de IA (auditoria vs. SVG-fonte); paleta bate com GDD §13.3 na captura.
- [ ] `alt_text` por arquivo; manifesto com hash/licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- Malha de bandeira (6 segmentos/pivôs) é do bloco 040–051 — UV final depende dela **[NV]**.
- Símbolo simplificado p/ tecido depende da marca 001–002; se a marca atrasar, usar chevron
  geométrico provisório registrado como dívida.
- Desbotamento T2 pode confundir-se com nó de cor neutra — validar com daltonismo simulado.
