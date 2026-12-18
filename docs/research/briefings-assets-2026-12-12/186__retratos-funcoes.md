# 186 — Retratos das seis funções

| Campo | Valor |
|---|---|
| ID / arquivo | 186__retratos-funcoes |
| Asset (pt-BR) | Retratos em busto 3/4 das seis funções (Intelectual, Artesão, Agitador, Camponês, Guerreiro, Aliança Mercantil) |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P1 (ícone-vetor P0 é do bloco 010–024/§7.2) |
| Depende de (IDs) | 001–002 (direção); rig/silhuetas 070–079; 189 (folhas casam com retrato) |
| Bloqueia (IDs) | telas de embarque/seleção (207–218); 187 (loading pode reusar) |
| Impacto no jogador | identidade / legibilidade na seleção de função |
| Esforço estimado | L — 6 retratos (encomenda) + variantes de expressão mínima |
| Estado no repo hoje | ausente (nenhum retrato; avatares são cubos facetados) |

## 1. Objetivo e papel no jogo

Síntese §2.2: "Retratos: busto 3/4 por função (P1; ícone-vetor P0)". Uso: embarque (escolha das
5 funções distintas — loop de partida GDD §7.2), placar pós-partida e retrato de PNJ quando
negocia (síntese §2.4). Função é definida pela **função material** e ferramenta-assinatura
(síntese §2.2/GDD §13.5), nunca por etnia/gênero/religião: variação corporal ortogonal à função
(alturas, corpos, idades aparentes diversas distribuídas sem regra), conforme §13.5 e síntese
§2.2. Sem retrato: seleção usa ícone-vetor + nome (fallback P0 suficiente).

## 2. Direção (visual/sonora/de conteúdo)

Busto 3/4, fundo neutro por rota de origem da função (paleta §13.3 [HIPÓTESE] dessaturada),
ferramenta-assinatura ao ombro/mão (prancheta+panfletos; martelo-bigorna-maleta; alicate+rolo de
cartazes c/ capuz dobrado; enxada+alforje; escudo-piquete encostado; bolsa+livro de rotas —
síntese §2.2). Expressão neutra de trabalho (sem sorriso de propaganda, sem fúria): o rosto é
"quem faz", não "quem brilha" (GDD §5.1/§13.5).

**LOCKS:** 6 ferramentas-assinatura fiéis à síntese §2.2; enquadramento 3/4 idêntico; fundo por
rota; variação corporal ortogonal (nenhuma função = um grupo).
**EXCLUDES:** texto/logo por IA (nome da função é UI, nunca pintado); pessoa real/autor famoso
como modelo; estereótipo étnico/religioso/de gênero; glamour de herói; foto de banco com rosto
de terceiro sem licença plena.

### Prompt-brief completo — rascunho de bloco SEM rosto-texto (composição)

> **ROLE/PURPOSE:** thumbnail de composição p/ retrato de função (comissionado depois).
> **SUBJECT (modelo Artesão):** busto 3/4 de trabalhador genérico de avental pesado segurando
> martelo, bigorna-maleta ao fundo, expressão neutra de trabalho.
> **VIEW:** busto três-quartos, câmera à altura dos olhos, fundo liso ocre.
> **ART DIRECTION:** pintura digital plana low-poly dessaturada, contorno limpo, luz difusa de
> janela, sem fotorealismo.
> **GAME-SCALE READ:** ferramenta-assinatura legível a 64 px; rosto neutro legível a 128 px.
> **TECHNICAL OUTPUT:** 1:1, fundo opaco, cabeça+ombros com respiro.
> **LOCKS:** enquadramento e paleta da rota; variação corporal conforme §2 acima.
> **EXCLUDE:** **texto, letras, logo, marca d'água, assinatura**, rosto de celebridade/pessoa
> identificável, sorriso de propaganda, aura/brilho de escolhido, moldura de foto.

## 3. Entregáveis (lista fechada)

6 retratos PNG 1024×1024 (fundo opaco) + crop circular 512² p/ cartas de embarque + camadas-fonte
fora do pacote. Um por função:

| # | Função | Fundo (rota) | Ferramenta no quadro | `alt_text` |
|---|---|---|---|---|
| 1 | Intelectual | Central (cinza/ocre) | prancheta com panfletos, mapa enrolado às costas | "Retrato do Intelectual em avental de trabalho, prancheta de panfletos na mão e mapa enrolado nas costas." |
| 2 | Artesão | Central-Industrial (grafite/ferrugem) | martelo, bigorna-maleta ao fundo | "Retrato do Artesão de avental pesado com martelo; maleta-bigorna ao fundo." |
| 3 | Agitador | Superior (verde-água) | alicate, rolo de cartazes, capuz dobrado no ombro | "Retrato do Agitador com capuz dobrado no ombro, alicate na mão e rolo de cartazes." |
| 4 | Camponês | Delta (verde-pântano/barro) | enxada ao ombro, alforje | "Retrato do Camponês com enxada ao ombro e alforje de sementes na cintura." |
| 5 | Guerreiro | Central (faixa vermelha) | escudo-piquete retangular encostado (não medieval) | "Retrato do Guerreiro ao lado do escudo-piquete retangular de tábuas." |
| 6 | Aliança Mercantil | Delta (azul de água rasa) | bolsa transversal, livro de rotas | "Retrato da Aliança Mercantil com bolsa transversal e livro de rotas sob o braço." |

Expressões: 1 neutra por retrato (sem set de emoções no MVP — sem facial rig completo, síntese
§2.2).

## 4. Especificações técnicas

PNG sRGB 1024×1024 + círculo 512² (corte documentado); camadas .kra fora do pacote; sem texto
queimado (nome da função é elemento UI — telas 207–218). Cor de equipe, quando houver, é faixa
geométrica na roupa, nunca pele/aura (síntese §2.3).

## 5. Caminho de produção (encomenda)

1. Thumbnails por IA (§2) p/ aprovar enquadramento/ferramentas — descartados após aprovação.
2. Encomenda a ilustrador(a) com cessão FOSS (§6); modelos de referência só com consentimento/
   licença arquivada (nenhum rosto de terceiro sem cessão de imagem **[NV]** sem documento).
3. Pintura em Krita por camadas; casamento com as folhas do 189 (mesma roupa/ferramenta).
4. Crops de carta; manifesto; créditos. Greybox: ícone-vetor do bloco 010–024.

## 6. Licença e proveniência (ação obrigatória) — cessão escrita FOSS (cláusulas mínimas)

1. Identificação: 6 retratos listados, autor(es), data, entregáveis (PNG + círculos + .kra).
2. Cessão patrimonial mundial/perpétua/irrevogável/royalty-free, transferível e sublicenciável:
   reproduzir, adaptar (crops, fundos), incorporar ao jogo e forks, usar em loja/press kit.
3. Licença pública final **CC0-1.0 ou CC BY 4.0** (escolher no ato); vedado -SA/-NC/-ND
   (síntese §0.4); texto em `LICENSES/` + snapshot datado no manifesto.
4. Direitos de imagem/modelos: toda pessoa-modelo (se houver referência fotográfica) com termo
   de consentimento arquivado; vedado retratar pessoa real identificável sem esse termo.
5. Direitos morais: crédito acordado (Créditos/embarque); adaptação técnica (crop circular) não
   é mutilação.
6. Originalidade/garantias; terceiros só declarados (OFL p/ eventuais letreiros — **este ID não
   pede letreiro**); divulgação de uso de IA pelo autor; zero texto/logo gerado por IA.
7. Camadas-fonte entregues e editáveis pela comunidade.
8. Não revogação (cópias distribuídas sobrevivem), salvo descumprimento material não sanado.
9. Valor/anexo e assinaturas — **[NV]** até orçamento/minuta; sem estimativa neste briefing.

Ferramentas: Krita GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING ·
free software **[EV]** https://www.krita.org/en/features/ . Lettering (UI, fora deste ID) só OFL:
Anton **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb ·
Oswald **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb ·
Archivo **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb .
**WPA/Commons não se aplica** a retrato (ninguém deve "vestir" foto histórica de terceiro);
retrato é desenho original encomendado. Manifesto §11 da síntese por arquivo.

## 7. Acessibilidade e localização

- `alt_text` por retrato (na função: também o nome+papel em texto UI — a imagem nunca é o único
  portador da função).
- Variação corporal ortogonal auditada (§8): nenhum traço conjunto função×grupo.
- Contraste fundo/rosto ≥3:1; retrato legível em escala de carta e a 200% (sem pixelar o(s) —
  fonte 1024² cobre).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cessão + termos de modelo arquivados antes dos PNGs finais; camadas entregues.
- [ ] 6 retratos nos enquadramentos/ferramentas do §3; casamento visual com o 189 conferido.
- [ ] Auditoria §13.5: nenhuma função associada a etnia/gênero/religião (revisor nomeado).
- [ ] Zero texto/logo de IA; `alt_text` publicado; crops circulares sem corte de ferramenta.

## 9. Riscos, alternativas e pendências [NV]

- Consentimento de modelos de referência: **[NV]** até cada termo existir (sem termo, referência
  é só thumbnail genérico de IA descartado — nunca rosto de banco).
- Direitos morais de retratados fictícios são do autor; cessão cobre uso, não "posse" do desenho
  como autoria do projeto (crédito preservado).
- Se a encomenda atrasar, embarque usa ícone-vetor (P0) — retrato é P1 justamente por isso.
