# 183 — Key art hero (mestra)

| Campo | Valor |
|---|---|
| ID / arquivo | 183__key-art-hero |
| Asset (pt-BR) | Arte-chave hero: 3 rotas convergindo à Ilha Central, grupo ≥2 por rota |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | 001–002 (direção/marca); 181 (banners); 182 (idioma de mural); forks de tela 187/188 |
| Bloqueia (IDs) | 187 (tela-título/loading), 188 (OG/GitHub), distribuição 240–254 (loja/press kit) |
| Impacto no jogador | identidade — é a primeira imagem do jogo (título/loja/compartilhamento) |
| Esforço estimado | XL — encomenda com cessão escrita, 3840×2160, composições/crops múltiplos |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Imagem-mestra de título/loja/OG (síntese §8.3): mestre 3840×2160, 3 rotas → Ilha Central, grupo
≥2 por rota (sem salvador único — GDD §13.5/HIPÓTESE "tomada enquadra ≥2 aliados"). É a fonte dos
crops de 187/188 e das cápsulas de loja (síntese §10). Conceito: arquipélago low-poly visto de
oblique alta; Superior (verde-água/terracota) à esquerda, Central (grafite/ferrugem) ao centro-
fundo, Delta (verde-pântano/azul) à direita-baixo, Ilha Central de gesso ao centro com os 3 Nós
e bandeiras dos dois lados (181). Texto/logo **nunca** na arte — entram como camada UI/vetorial
depois (187). Sem este asset: tela-título com frame in-engine puro (fallback aceitável, §187).

## 2. Direção (visual/sonora/de conteúdo)

Síntese §8: low-poly facetado, textura só de apoio dessaturada; grupo ≥2 em cenas de tomada;
**texto nunca em modelo de imagem; logo nunca por IA**. GDD §5.4: identidade nas ilhas, não em
elenco carismático; §5.3: sem heroísmo fantástico/militarismo vazio.

**LOCKS:** 3 rotas distinguíveis por paleta/silhueta; Ilha Central intacta ao centro (vitória =
autogestão, a Sede pode permanecer de pé — GDD §6.2); ≥2 figuras por rota em tarefa; nenhuma
figura maior/dominante.
**EXCLUDES:** texto/letreiro gerado por IA; logo por IA; herói solitário em destaque/aura;
marca real; artista vivo como referência; fantasia tecnológica épica (GDD §13.1 recusa Paragon).

### Prompt-brief completo — rascunho de composição SEM texto/logo

> **ROLE/PURPOSE:** thumbnail de composição p/ key art hero de Insurgência (FOSS, Bevy low-poly).
> **SUBJECT:** arquipélago de ilhas low-poly em diagonal convergente; floresta+aqueduto à
> esquerda, cidade/fábrica ao centro-fundo, delta de palafitas e barca à direita; ilha central
> de gesso com três nós e mastros ao centro; pequenos grupos de trabalhadores em tarefa em
> cada rota.
> **VIEW:** oblique alta três-quartos, horizonte no terço superior, ilha central no centro.
> **ART DIRECTION:** low-poly facetado, paletas GDD §13.3 por rota dessaturadas, luz de fim de
> tarde difusa, neblina leve ao fundo, sem fotorealismo.
> **GAME-SCALE READ:** silhuetas das 3 rotas + Ilha Central legíveis a 320 px de largura.
> **TECHNICAL OUTPUT:** 16:9, opaco, área inferior limpa p/ lockup UI posterior.
> **LOCKS:** ≥2 figuras por rota, Ilha Central intacta, zero texto.
> **EXCLUDE:** **texto, letras, logo, símbolo de marca, marca d'água, assinatura**, herói
> solitário em destaque, explosão/destruição da Sede, arco de energia/magia, moldura de mockup,
> duplicata cortada na borda.

## 3. Entregáveis (lista fechada)

| # | Peça | Export | Uso | `alt_text` |
|---|---|---|---|---|
| 1 | Mestre hero | PNG 3840×2160 (sRGB) + fonte em camadas fora do pacote | fonte de todos os crops | "Arquipélago em três rotas convergindo a uma ilha central de gesso; grupos de trabalhadores em cada rota, sem texto." |
| 2 | Crop título 16:9 | PNG 1920×1080 | tela-título (187) | idem, recorte central |
| 3 | Crop vertical | PNG 1080×1920 (derivado seguro) | loading vertical/mobile futuro | "Recorte vertical do arquipélago: ilha central ao centro, rotas acima e abaixo." |
| 4 | Poster sem texto | PNG 2480×3508 (A4 300 dpi derivado) | press kit/loja física digital | "Pôster sem texto do arquipélago das três rotas convergindo à ilha central." |

Texto (título do jogo) é camada separada vetorial do 187 — **o PNG mestre não contém lettering
algum**.

## 4. Especificações técnicas

Mestre 3840×2160 sRGB (síntese §8.3); crops derivados com margem de segurança documentada no
manifesto; sem ICC embutido divergente (QA §11.2 item 9 da síntese: textura s/ ICC). Versões de
loja (Steam etc.) são do bloco 240–254 — este ID entrega só o mestre+crops acima. Arquivo-fonte
em camadas (.kra) fora do pacote (síntese §11.1).

## 5. Caminho de produção (encomenda)

1. Thumbnail por IA (§2) p/ aprovar composição com o coordenador — material de trabalho, não
   entregável.
2. Brief ao ilustrador (pessoa/coletivo) com paletas §13.3, thumbnails aprovados e mapa de
   silhuetas das ilhas (bloco 080–095); **cessão escrita FOSS assinada antes da pintura final** (§6).
3. Pintura digital em Krita (camadas), releitura de escala a 320 px, crops conferidos.
4. Lockup de título é trabalho separado (187); aqui, zero letra.
5. Manifesto + créditos. Greybox: frame in-engine da Ilha Central (loop de título, síntese §9).

## 6. Licença e proveniência (ação obrigatória) — cessão escrita FOSS (cláusulas mínimas)

1. Identificação da obra/autor(es), data, entregáveis (PNGs do §3 + camadas-fonte .kra).
2. Cessão patrimonial mundial, perpétua, irrevogável, royalty-free, transferível/sublicenciável:
   reproduzir, distribuir, adaptar, recortar (crops §3), compor com logo/UI, incorporar ao jogo,
   loja e forks.
3. Licença pública final **CC0-1.0 ou CC BY 4.0** (uma, escolhida no ato); vedado -SA/-NC/-ND
   (síntese §0.4); texto integral em `LICENSES/`; snapshot datado no manifesto.
4. **Sem texto/logo de IA** na obra entregue; divulgação escrita de qualquer uso de IA em
   etapas (thumbnail do §2 é do projeto, não do autor — registrar no manifesto).
5. Garantia de originalidade; terceiros só licenças declaradas (OFL/CC0/CC BY); nenhum material
   de artista vivo como referência imitada.
6. Direitos morais: crédito acordado em Créditos/press kit; crops de loja não são mutilação.
7. Fontes editáveis entregues; comunidade pode editar/recompor.
8. Não revogação (cópias distribuídas sobrevivem) exceto descumprimento material não sanado.
9. Valor/anexo comercial e assinaturas — **[NV]** até orçamento/minuta (lista de cláusulas, não
   parecer jurídico).

Ferramentas: Krita GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING ·
free software **[EV]** https://www.krita.org/en/features/ ; Inkscape (crops/símbolo de apoio)
**[EV]** https://inkscape.org/about/license/ · pt-BR
https://inkscape.org/pt-br/sobre/licenciamento/ (arquivos são do criador).
Lettering **não** faz parte deste ID; quando entrar (187), só OFL: Anton **[EV]**
https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb · Oswald **[EV]**
https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb · Archivo **[EV]**
https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb ; Bebas OFL **[EV]**
https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb (glifos [NV]).
OG/GitHub derivados (188) seguem regras próprias **[EV]** (Meta/GitHub no 188).
Manifesto §11 da síntese.

## 7. Acessibilidade e localização

- `alt_text` do mestre propagado a OG/título (188/187); arte nunca é única portadora de
  informação (título do jogo é texto UI real, não pixel pintado).
- Rotas distinguíveis por silhueta+paleta, não só matiz; teste em escala 320 px com daltonismo
  simulado (forma das ilhas → 184).
- Sem versões localizadas da arte (texto é camada UI pt-BR/EN do 187) — evita re-encomenda.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cessão assinada antes do PNG final; camadas-fonte arquivadas fora do pacote.
- [ ] 3840×2160 sRGB; crops §3 sem corte de figura-chave; área de lockup livre conferida.
- [ ] Zero texto/logo/marca na arte (inspeção pixel + comparação com camadas).
- [ ] Grupos ≥2/rota e Ilha Central intacta visíveis a 320 px (registro em captura).
- [ ] `alt_text` + manifesto (licença, autor, hash) completos.

## 9. Riscos, alternativas e pendências [NV]

- Contratação/valor de ilustrador: **[NV]**; alternativa = rascunho IA + repintura interna
  registrada (a cessão continua necessária p/ qualquer colaborador externo).
- Composição pode colidir com silhuetas finais do bloco 080–095 — travar mapa-síntese antes.
- Se a encomenda atrasar, 187 usa frame in-engine e 188 usa screenshot mestre (síntese §9/§10)
  sem bloquear o P0.
