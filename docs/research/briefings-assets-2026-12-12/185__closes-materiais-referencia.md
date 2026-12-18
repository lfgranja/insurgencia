# 185 — Closes de materiais (referência)

| Campo | Valor |
|---|---|
| ID / arquivo | 185__closes-materiais-referencia |
| Asset (pt-BR) | Pranchas de close fotográfico/pictórico de materiais e objetos-chave |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P1 |
| Depende de (IDs) | 170–177 (texturas); **178/179/180** (cartaz/placa); props 040–051; 184 (concepts) |
| Bloqueia (IDs) | passadas de textura dos blocos 080–110; 189 (folhas consomem os closes) |
| Impacto no jogador | indireto (qualidade dos materiais em jogo) / imersão |
| Esforço estimado | M — 6 pranchas (4 pedidos da síntese + 2 de apoio) |
| Estado no repo hoje | ausente (nenhuma textura em runtime) |

## 1. Objetivo e papel no jogo

Síntese §8.3: "Closes materiais (coleta, cartaz, máquina+alavanca, ponte) — referência p/
modelagem texturizada". São pranchas de referência (não entram no cliente): macro de caixotes de
coleta com altura de estoque, papel de cartaz colado (vinco/umidade/fita), metal de máquina +
manivela/alavanca com desgaste de uso, encaixe de tábuas de ponte provisória com oscilação.
Ligações: ponto de coleta (síntese §3.5), Propaganda (178/179), máquinas da Greve (§3.2),
alavancas da Montanha (§3.4). Sem closes: texturização por intuição; fallback = fotos de
referência livres arquivadas com licença (passo §5.2).

## 2. Direção (visual/sonora/de conteúdo)

Macro documental sob luz difusa de canteiro; materiais reais primeiro (madeira serrada crua,
papel fosco, chapa/ferrugem, tábua molhada) — a versão low-poly do jogo (bloco 170–177) é
**derivada** destes closes, dessaturada p/ paleta §13.3. Sem pessoas em foco; mãos só como
escala quando indicado, sem rosto.

**LOCKS:** luz e escala declaradas por prancha; desgaste real nos mesmos pontos do kit 178.
**EXCLUDES:** texto/logo de IA (letreiros = borrão; o cartaz do close é render do template real
178/179, não pintura de IA); marca real em máquinas; referência a fotógrafo vivo como estilo;
estetização da miséria (GDD §13.5) — close é de **material**, não de cenário de pobreza.

### Prompt-brief completo — rascunho de macro SEM texto (só onde não houver foto licenciável)

> **ROLE/PURPOSE:** rascunho de close de material p/ referência de textura.
> **SUBJECT:** tábuas de ponte provisória recém-aparafusadas sobre viga, serragem e tábua
> molhada na extremidade, parafuso e grampo visíveis.
> **VIEW:** macro três-quartos a 0,5 m, profundidade de campo rasa moderada.
> **ART DIRECTION:** pintura documental dessaturada, luz difusa de canteiro, sem fotorealismo
> obrigatório (referência de forma/cor).
> **GAME-SCALE READ:** encaixe legível; textura de veio/ferrugem reproduzível a 512² no jogo.
> **TECHNICAL OUTPUT:** 1:1, opaco.
> **LOCKS:** material e desgaste declarados, sem pessoas.
> **EXCLUDE:** **texto, letras, números, logo, marca, marca d'água**, mãos com rosto, cenário.

## 3. Entregáveis (lista fechada)

6 pranchas PNG 2048×2048 (referência; fora do pacote do jogo), cada uma com folha de anotação
(luz/escala/material/licença) em camada separada:

| # | Prancha | Conteúdo | `alt_text` |
|---|---|---|---|
| 1 | CLOSE-01 coleta | pilha de caixotes de madeira+sacos em 3 alturas (cheio/minguando/esgotado) sobre plataforma | "Três pilhas de caixotes e sacos em alturas decrescentes sobre plataforma de madeira." |
| 2 | CLOSE-02 cartaz | parede com lambe COM-1 E2 aplicado (render do 178, umidade subindo da base) + fita | "Close de parede com cartaz de papel vincado e úmido na base, preso com fita amarelada." |
| 3 | CLOSE-03 máquina | lateral de máquina industrial: correia, manômetro, válvula, óleo escorrido | "Close de lateral de máquina: correia, manômetro redondo, válvula e ferrugem com óleo." |
| 4 | CLOSE-04 alavanca | manopla de alavanca com entalhe de posição, base de ferro, mão de escala | "Close de manopla de alavanca de ferro sobre base com três entalhes de posição." |
| 5 | CLOSE-05 ponte | encaixe de tábuas de ponte provisória s/ viga (rascunho §2 ou foto) | "Close do encaixe de tábuas de ponte sobre viga, com parafuso, grampo e madeira molhada." |
| 6 | CLOSE-06 placa | chapa ILHA-1 E2 de perto (render do 180) — ferrugem de parafuso | "Close de placa de ilha esmaltada com ferrugem escorrendo do parafuso inferior." |

## 4. Especificações técnicas

Referência fora do cliente (manifesto `tipo: referencia`); derivados de textura pertencem ao
170–177 (PNG→GLB/KTX2 conforme síntese §0.3). Escala declarada em cm por prancha; closes de
render (02/06) exportados na resolução final do 178/180 p/ julgar nitidez.

## 5. Caminho de produção

1. **Foto licenciável primeiro**: buscar foto CC0/documental de material com licença arquivada
   (manifesto por arquivo); se não houver, rascunho por IA (§2) + repintura Krita.
2. Renders 02/06 gerados dos templates reais 178/180 em cena de parede (captura minimizada).
3. Anotar luz/escala/ponto-de-desgaste em camada separada; revisar com o responsável de
   texturas (170–177) antes de arquivar como alvo.
4. Arquivar fora de `assets/` do jogo ou em `docs/evidencias/` com licença junto (nunca misturar
   com textura embarcada sem linha no manifesto).

## 6. Licença e proveniência (ação obrigatória)

- Foto de terceiro só com URL+licença verificadas na fonte e snapshot datado; CC0/CC BY aceitos,
  BY-SA/NC/ND = fora das texturas derivadas (síntese §0.4). Preview de agregador **não** é
  licença (GDD §14.7).
- **Krita** (repintura/anotações) GPLv3 **[EV]**
  https://invent.kde.org/graphics/krita/-/raw/master/COPYING · free software **[EV]**
  https://www.krita.org/en/features/ ; **Inkscape** (folhas de anotação) **[EV]**
  https://inkscape.org/about/license/ (obra do criador sob sua licença).
- **Inkscape/Krita p/ renders**: templates 178/180 já licenciados nos seus IDs (OFL das fontes:
  Anton **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb ·
  Oswald **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb ·
  Archivo **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb).
- **WPA/Commons**: closes históricos de obra/fábrica são PD por arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ; federal c/
  ressalva **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Copyright_rules_by_territory/United_States ·
  https://commons.wikimedia.org/wiki/Template:PD-USGov ; licença na página do arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Licensing . Uso = **referência interna**; para virar
  textura embarcada exigiria contexto/edição explícitos (síntese §8.2) — este ID não pede embutir.
- Manifesto §11 por prancha (fonte_url, licença, autor/fotógrafo, data, hash quando houver arquivo).

## 7. Acessibilidade e localização

- Pranchas são referência interna; `alt_text` por prancha p/ docs com leitor de tela.
- Anotações pt-BR com unidades métricas; glossário de materiais na folha.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 6 pranchas com anotação (escala/luz/material) e licença arquivada ou declaração de
      rascunho-IA+repintura.
- [ ] Nenhuma marca real legível; zero texto de IA (renders usam templates reais).
- [ ] CLOSE-02/06 conferidos contra 178/180 em 100% (mesma folha, mesma luz declarada).
- [ ] Responsável de texturas (170–177) aprovou cada prancha como alvo reproduzível a 512².

## 9. Riscos, alternativas e pendências [NV]

- Foto documental exata (ponte provisória BR) pode não existir licenciada — rascunho §2 é o
  fallback planejado, não improviso.
- Direitos de imagem de ferramentas/marcas em fotos: **[NV] revisão por arquivo**.
- Se 170–177 escolher outro regime de textura (KTX2 externo), os closes continuam válidos
  (são referência, não formato).
