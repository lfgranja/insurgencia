# 170-189 — Não criados: texturas, cartazes, murais, key art, retratos

Auditoria de assets **não criados** dos briefings 170-189
(`docs/research/briefings-assets-2026-12-12/170__*.md` … `189__*.md`),
em 2026-12-12. Escopo: só o que pertence a 170-189. Nenhum asset foi
criado ou baixado nesta auditoria (só metadados de API via web primária).

## Resumo executivo

- **Criados pertencentes a 170-189: 0.** Todos os 20 IDs estão
  `NAO-CRIADO` ou `BLOQUEADO`; nenhum entregável do §3 de qualquer
  briefing 170-189 existe no repo.
- Contagens por ID (20): **9 `NAO-CRIADO`** (170, 171, 172, 173, 174,
  175, 176, 177, 185) · **11 `BLOQUEADO`** (178, 179, 180, 181, 182,
  183, 184, 186, 187, 188, 189).
- Contagens por linha/subitem da tabela (23 linhas; 175 e 187 abertos
  em subitens de status distinto): **11 `NAO-CRIADO` · 12 `BLOQUEADO`**.
- Inventário bruto (comando do pedido, `assets tools docs`):
  `find … -iname '*.png' -o -iname '*.jpg' -o -iname '*.svg' -o -iname '*.kra' -o -iname '*cartaz*' -o -iname '*poster*' -o -iname '*textura*'`
  = **251 arquivos**. Excluídos por instrução (já criados de
  marca/ícones/paineis/atlas/favicon/app em `assets/core/ui/…`,
  `tools/originals/marca/`, `tools/originals/ui/icones/` e `docs/brand/`
  com `folha-de-marca.png/.pdf`) = **196**. Restam 55, dos quais
  **nenhum pertence a 170-189 como asset**: 41 PNGs de prompts Kenney
  (`assets/core/ui/prompts/kenney/…`, briefing 018), 2 screenshots de
  evidência (`docs/evidencias/…`), 10 arquivos `.md` de briefing cujo
  nome casa `*textura*/*cartaz*/*poster*` (007, 170-175, 178, 179, 236 —
  são as specs, não entregáveis), `tools/originals/piloto-003/piloto.png`
  e `tools/spike-hanabi/assets/radial.png`.
- Confirmações pedidas:
  - **Texturas Poly Haven/ambientCG baixadas? Não.** Zero `.jpg` em
    `assets/`+`tools/`, zero `.kra` no repo inteiro,
    `assets/modulos/insurgencia-vanilla/texturas/` contém só `README.md`,
    e `assets/manifest.json` tem 0 ocorrências de
    concreto/ferrugem/madeira-tabuas/terra-floresta/lama/pedra/gesso/
    decal/cartaz/COM-1/CORP-1/mural/key-art/retrato (busca local).
    `assets/LICENSES/` tem só textos genéricos
    (`CC0-1.0.txt`, `CC-BY-4.0.txt`, `MIT.txt`, `OFL-1.1.txt`) — nenhum
    snapshot datado por asset 170-175.
  - **Templates SVG de cartazes? Não.** Zero SVG com `campo_*`
    (`grep campo_com1/campo_corp/campo_ilha/estampa_simbolo` em
    `assets tools docs`: sem matches); todos os SVG existentes são de
    marca/ícones/favicon (excluídos).
  - **Key art / concepts / murais / retratos? Não.** Busca por nome
    (`conceito|mural|key-art|retrato|close|folha|banner|loading|og`)
    sobre os 251: nenhum arquivo de imagem; só os `.md` dos briefings.
  - **APIs seguem acessíveis para download 1K? Sim (metadados).**
    Poly Haven: os 7 slugs primários dos briefings responderam ao vivo
    em 2026-12-12 com `Diffuse`/`nor_gl`/`Rough` em 1k (ver §Web).
    ambientCG: API v3 `q=concrete` retornou `Concrete049` com pacote
    `1K-JPG` listada; licença CC0 1.0 na doc oficial. Nenhum binário
    foi baixado nesta auditoria — acessibilidade ≠ download executado.
  - **Inkscape local? Ausente [EV local].** `command -v inkscape` →
    vazio/`INKSCAPE_NOT_FOUND`; `inkscape: command not found`.
    Alternativas locais presentes: Krita 6.0.4.1 (`/usr/bin/krita`),
    Pillow 12.3.0, ImageMagick `convert` com delegate RSVG/librsvg
    2.62.4 (binário `rsvg-convert` ausente; `cairosvg` ausente).

## Web primária (mínima, EN/PT)

- **Poly Haven API (EN, primária)** — `GET https://api.polyhaven.com/files/{slug}`
  consultado ao vivo; chaves 1k JPG presentes nos 7 slugs, tamanhos
  batendo com os `[EV]` dos briefings: `concrete_floor` diff 927975 /
  nor_gl 883889 / rough 503981 B (170); `rusty_metal_sheet` 793031 /
  409291 / 626838 (171); `weathered_planks` 599581 / 681552 / 218802
  (172); `forest_floor` 1329853 / 1380104 / 736353 (173);
  `brown_mud_02` 527741 / 1397011 / 422119 (174);
  `rock_surface` 886291 / 1152344 / 642680 e `white_plaster_rough_01`
  628421 / 384190 / 594450 (175 pedra/gesso). URLs 1K do tipo
  `https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/{slug}/…_1k.jpg`.
- **ambientCG API (EN, backup)** — `GET https://ambientcg.com/api/v3/assets?q=concrete&type=material&limit=3&include=downloads,maps,title`
  retornou `Concrete049` (mapas
  color/displacement/normal/roughness/ambient-occlusion) com download
  `Concrete049_1K-JPG.zip`; doc `https://docs.ambientcg.com/license`
  declara CC0 1.0 Universal p/ todos os assets. Orientação GL/DX do
  `normal` ambientCG segue **[NV]** (como nos briefings).
- **PT:** busca web em português sobre API/licença retornou rate-limit
  (HTTP 429) nesta sessão — **[NV]**; não afeta a conclusão, pois a
  fonte primária (API + doc de licença) é EN e foi lida ao vivo.
- **Local [EV]:** `command -v inkscape` vazio (acima); Krita/Pillow/
  librsvg-delegate presentes. Script Python é alternativa **viável
  em princípio** p/ gerar SVG-fonte com `<text id="campo_*">` vivo
  (XML textual) e rasterizar via librsvg, mas os briefings 178-181/187
  prescrevem autoria no Inkscape (camadas nomeadas) — trocar o
  caminho exige decisão registrada; nada foi gerado aqui.

## Tabela por ID/subitem

Legenda: `NAO-CRIADO` = executável sem comissão nem Inkscape, mas não
executado. `BLOQUEADO` = depende de comissão/pintura humana (key art,
murais, retratos, concepts/folhas pintados) ou de autoria SVG no
Inkscape **ausente localmente [EV]**, ou de entregável bloqueado
desses. Evidências locais de 2026-12-12 salvo indicação contrária.

| ID | entregável | status | evidência | depende | próximo passo | bloqueador |
|---|---|---|---|---|---|---|
| 170 | Concreto Cidade PBR 512²: diff + nor_gl + rough (+ metallic_roughness empacotado) + manifesto/licença + captura 3×3 | NAO-CRIADO | 0 arquivos `concreto-cidade*`; `texturas/` só README; manifesto 0 entradas | spike textura Bevy 003-007 [NV]; 001-002 | baixar só 1K `concrete_floor` (§5.1), dessaturar, descender 512², teste cubo 3×3 --minimizado | — (só execução pendente; API 1K ao vivo) |
| 171 | Ferrugem chapa Industrial PBR 512²: diff + nor_gl + metallic_roughness (G fonte, B autoral) + manifesto/licença + captura | NAO-CRIADO | 0 arquivos `ferrugem-chapa*`; idem acima | spike 003-007 [NV]; 170 (pipeline) | baixar 1K `rusty_metal_sheet`, empacotar G/B registrando autoria do B, teste 3×3 | — (decisão do canal B é de execução, não bloqueio) |
| 172 | Tábuas madeira PBR 512²: diff + nor_gl + rough/master (+ empacotado B=0) + captura ponte/barricada | NAO-CRIADO | 0 arquivos `madeira-tabuas*` | spike 003-007 [NV]; 170 | baixar 1K `weathered_planks`, inspeção orientação/largura, descender, teste 3×3 + peça | — |
| 173 | Terra Floresta PBR 512²: diff + nor_gl + rough (+ empacotado B=0) + captura | NAO-CRIADO | 0 arquivos `terra-floresta*` | spike 003-007 [NV]; 170 | baixar 1K `forest_floor`, dessaturar, descender, teste 3×3 | — |
| 174 | Lama Delta PBR 512²: diff + nor_gl + rough (+ empacotado B=0) + captura c/ água 175 | NAO-CRIADO | 0 arquivos `lama-delta*` | spike 003-007 [NV]; 170; água 175 | baixar 1K `brown_mud_02`, conferir contraste úmido do rough, teste ao lado do plano d'água | — (cena-margem depende do 175c, não criado) |
| 175a | Pedra talude PBR 512² (diff/nor_gl/rough + empacotado) | NAO-CRIADO | 0 arquivos `pedra-talude*` | spike 003-007 [NV]; 170-174 | baixar 1K `rock_surface`, pipeline 170 | — |
| 175b | Gesso Ilha Central PBR 512² (diff/nor_gl/rough + empacotado) | NAO-CRIADO | 0 arquivos `gesso*` (exceto `.md` do briefing) | spike 003-007 [NV]; 170-174 | baixar 1K `white_plaster_rough_01`, conferir W×H antes do descenso (§4) | dimensão não-quadrada da fonte segue [NV] até download |
| 175c | Água rasa gerada: master 1024 fora do pacote + diff/nor_gl/rough 512² derivados pós-reparo de seam + ficha prompt/ferramenta | NAO-CRIADO | 0 arquivos `agua-rasa*`; nenhuma geração registrada em manifesto | spike 003-007 [NV]; 174 (margem) | gerar 1 master (prompt §5), reparo offset-wrap, derivar nor/rough, teste 3×3 duplo | geração + costura não executadas; termos da ferramenta geradora [NV] — não embarcar sem snapshot |
| 176 | 8 decals de desgaste RGBA 512² c/ padding ≥32px (arranhão…fricção) + masters .kra fora do pacote | NAO-CRIADO | 0 arquivos `decals/`; 0 `.kra` no repo; Krita 6.0.4.1 presente [EV local] | 170/171; spike blend Bevy [NV] | pintar em Krita (produção própria, sem fonte de terceiro), Raster-QA --require-alpha, teste plano fino | autoria manual não executada (não é bloqueio de ferramenta) |
| 177 | 8 overlays de desgaste de papel RGBA 512×724 (vinco/umidade/rasgo/fita/sujeira) | NAO-CRIADO | 0 arquivos `desgaste-papel/`; 0 `.kra` | 176; templates 178-189 (grade de texto) | pintar em Krita c/ grade A4 (alpha ≤40% s/ texto), bake-teste em cartaz-modelo | grade definitiva depende dos templates 178/179 (bloqueados) — kit pode sair c/ grade-modelo registrada |
| 178 | Cartazes Comuna: COM-1 A3/A2, COM-2, COM-1P, COM-F, COM-X em E1/E2/E3 — SVG-fonte Inkscape `<text campo_*>` vivo + PNG 2× + alt_text | BLOQUEADO | 0 SVG `campo_com1*`; 0 PNG de cartaz; Inkscape ausente [EV local] | 001-002; fontes 010-024; 170-177 | instalar/aprovar Inkscape **ou** aprovar desvio p/ script Python gerador de SVG + raster librsvg; montar camadas fundo/pictograma/campo_*/desgaste | **Inkscape ausente p/ autoria SVG** (briefing exige SVG-fonte editável); rascunho IA de pictograma (§2) também não gerado |
| 179 | Cartazes Corporação: CORP-1, CORP-2, CORP-P em E1/E2/E3 — SVG vivo + PNG 2× + alt_text | BLOQUEADO | 0 SVG `campo_corp*`; 0 PNG de aviso; Inkscape ausente [EV] | 001-002; 010-024; 178 (kit único); 170-177 | idem 178 (mesmo caminho SVG); reusar kit do 178 | **Inkscape ausente**; kit de desgaste único depende do 178 |
| 180 | Placas ILHA-1 (12 nomes × 6 estados = 72 faces 1536×1024 + verso) + estênceis 6+4 — SVG-fonte + PNGs por script | BLOQUEADO | 0 `placa_ilha*`/estêncil; manifesto 0 ILHA-1; Inkscape ausente [EV] | 001-002; 178/179; placa-obelisco 040-051 | idem 178/179 p/ o SVG-mestre; script de export troca `<text>` (72 faces) | **Inkscape ausente** p/ o mestre; bitola/altura [NV] até teste em engine |
| 181 | Banners de facção T1/T2 ×2 + neutro T3 enrolado + faixa dos Nós — PNGs + SVG-fonte da estampa | BLOQUEADO | 0 arquivos `banner*`; Inkscape ausente [EV] | 001-002 (símbolo); 178/179; malha 040-051 | idem 178 p/ estampa vetorial; aplicar na malha quando existir | **Inkscape ausente**; UV final depende da malha 040-051 [NV] |
| 182 | 3 murais in-world 2048×1024 (M-SUP/M-CEN/M-INF), .kra em camadas, cessão FOSS assinada | BLOQUEADO | 0 arquivos `mural*`; nenhuma cessão em LICENSES além de textos genéricos | 001-002; 178/179; 170-177; paredes medidas | encomendar a muralista pt-BR c/ cessão escrita (§6) antes de qualquer PNG em assets/ | **comissão impossível p/ agente** (mural pintado + cessão/orçamento [NV]); thumbnail IA §2 não é entregável |
| 183 | Key art hero: mestre 3840×2160 + crop 1920×1080 + vertical 1080×1920 + pôster A4, fonte em camadas, cessão FOSS | BLOQUEADO | 0 arquivos `key-art*`/`poster*` (só o `.md` 236, fora do escopo); Inkscape/Krita p/ pintura não têm obra | 001-002; 181; 182 (idioma); silhuetas 080-095 | encomendar a ilustrador(a) c/ cessão assinada antes da pintura final; travar mapa-síntese | **comissão impossível p/ agente** (XL, cessão/orçamento [NV]) |
| 184 | 10 concepts rota×estado 1920×1080 (5 pares) + anotações em camada separada | BLOQUEADO | 0 arquivos `conceito*`; ambiente 080-095 ainda greybox (briefings) | 001-002; 080-095; 180; 182/183 | capturar greybox dos 5 enquadramentos --minimizado, rascunho IA s/ texto, repintura Krita par a par | repintura/pintura humana não executável nesta auditoria; enquadramentos dependem de 080-095 |
| 185 | 6 pranchas de close de referência 2048² (coleta/cartaz/máquina/alavanca/ponte/placa) + folhas de anotação | NAO-CRIADO | 0 arquivos `close-*`/`CLOSE-*`; nenhuma foto licenciada arquivada | 170-177; 178/179/180; 184; props 040-051 | foto CC0 licenciável primeiro por prancha; renders 02/06 dos templates reais quando 178/180 existirem | renders 02/06 dependem de 178/180 bloqueados; fotos-modelo não buscadas/arquivadas |
| 186 | 6 retratos de função 1024² + crops circulares 512² (.kra fora), cessão FOSS + termos de modelo | BLOQUEADO | 0 arquivos `retrato*`; nenhum termo/cessão em LICENSES | 001-002; rig 070-079; 189 | encomendar c/ cessão FOSS e consentimento de modelo (§6); casar c/ folhas 189 | **comissão impossível p/ agente** (retrato pintado + direitos de imagem [NV]) |
| 187a | Fundos título (claro+escuro 1920×1080) e loadings ×5 (crops 183/184) | BLOQUEADO | 0 fundos `loading*`/título; mestre 183 inexistente (linha acima) | **183**; 184; 001-002 | receber 183 (ou frame in-engine greybox registrado); cortes com grade de zona segura | **depende da key art comissionada (183)** e dos concepts (184) |
| 187b | Lockup de título como camada UI: SVG-fonte + PNG 2048 larg. c/ alpha | BLOQUEADO | lockups de `assets/core/ui/marca/` são marca 001-002 (excluídos, já criados) — **não** são o item 187.8; nenhum SVG 187; Inkscape ausente [EV] | marca 001-002; fontes 010-024; Bebas só após auditoria glifos [NV] | montar lockup a partir da marca travada (Anton) no caminho SVG aprovado | **Inkscape ausente** p/ autoria; glifos Bebas [NV] |
| 188 | Masters sociais: OG 1200×630, GitHub preview 1280×640 <1MB, OG escura, README hero + tags | BLOQUEADO | 0 arquivos OG/GitHub-preview; nenhum `og:image` novo localizado; mestre 183 inexistente | **183**; lockup 187.8; repo público | crop do mestre 183 (guias 1.91:1/2:1) + lockup; medir pesos por script; versionar URL | **depende da key art comissionada (183)**; cache por URL exige URL nova a cada troca |
| 189 | 5 folhas visuais Súditos/segurança 2048×1024 (frente/3-4/costas) + anotações paleta/sockets | BLOQUEADO | 0 arquivos `folha*` de personagem (só `docs/brand/folha-de-marca.png`, excluído/marca); rig 030-079 pendente nos briefings | rig 030-079; 186; 185 | pintura das folhas em Krita sobre silhuetas greybox; anotações Inkscape; casar c/ 186 | pintura/autoria humana não executável aqui; proporção depende do rig RI-HUM-01 [NV]; anotações SVG sem Inkscape |

## Notas de inventário (fora de 170-189, p/ não confundir)

- Entradas 170-175 dependem do spike de textura Bevy 003-007
  (sampler/repeat, empacotamento, PNG→GLB/KTX2) marcado **[NV]** nos
  próprios briefings — o `NAO-CRIADO` aqui é de **execução do
  download/descenso**, não de existência da fonte (API ao vivo, acima).
- Os 41 PNGs Kenney restantes e os SVGs de marca/ícones sob
  `tools/originals/` são criações de outros blocos (018/001-002/019-023
  etc.), excluídos por instrução — não contam como entrega de 170-189.
- `assets/core/ui/marca/` (lockups horizontais/empilhados) já existe e
  foi excluído; ele **não** supre 187b (lockup de título 2048 c/ alpha
  como camada UI do 187) nem 188 (OG/GitHub), que são derivados do 183.
- Nenhum `.kra` existe no repo (masters de 176/177/182/183/186/189
  todos por criar, fora do pacote quando existirem).

## Contagens finais

- IDs 170-189: **20** — `NAO-CRIADO` **9** · `BLOQUEADO` **11** · criados **0**.
- Linhas/subitens da tabela: **23** — `NAO-CRIADO` **11** · `BLOQUEADO` **12**.
- `BLOQUEADO` por motivo: comissão/pintura humana 182, 183, 184, 186,
  189 (+ derivados 187a, 188 via 183) · autoria SVG/Inkscape 178, 179,
  180, 181, 187b.
- Inventário: bruto **251** − excluídos já-criados **196** = **55**
  restantes, **0** pertencentes a 170-189 como assets.
