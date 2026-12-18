# 184 — Concepts por rota × estado

| Campo | Valor |
|---|---|
| ID / arquivo | 184__concepts-rotas-estados |
| Asset (pt-BR) | Arte conceitual: 5 cenários nomeados × 2 estados (latente / convertido) |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P1 |
| Depende de (IDs) | 001–002 (direção); blocos 080–095 (ambiente); 180 (placa/símbolo de estado); 182/183 (idioma) |
| Bloqueia (IDs) | 185 (closes de referência); 187 (fundos de loading); modelagem dos blocos 080–110 |
| Impacto no jogador | imersão — o antes/depois da ilha ensina o que a conversão muda |
| Esforço estimado | L — 10 concepts (5×2) em pintura digital; pares compartilham composição |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Síntese §8.3: "Concept por rota×estado (5 cenários nomeados × 2), loading + referência de
ambiente". Cada par mostra **o mesmo enquadramento** em Latente vs Convertido, para modelagem
(blocos 080–095/100–110) e para fundos de loading (187). Cenários nomeados: Floresta (aqueduto),
Montanha (alavancas), Cidade (praça/preparação), Industrial-Greve (fábrica), Delta-Mangue
(coleta/ponte). Ligações GDD: §8.2–8.4 (desafios), §13.3 (paletas por ilha), §5.4 (identidade
nas ilhas). Sem este asset: modelagem sem referência de estado; fallback = screenshots greybox
dos dois estados (úteis, mas sem direção de acabamento).

## 2. Direção (visual/sonora/de conteúdo)

Mesma câmera por par (LOCK de comparação); paleta da rota p/ ilha nos dois estados — o que muda
é **agenda material**: Latente = filas de Súditos em trabalho repetitivo, cartaz Corporação (179)
intacto, bandeira grafite enrolada/baixa, placa ILHA-1 estado 1–2; Convertido = grupo em tarefa
coletiva própria, cartaz Comuna/assembleia (178), bandeira terracota hasteada, placa estado 5–6,
posto de coleta ativo. Low-poly facetado dessaturado (síntese §8).

**LOCKS:** enquadramento idêntico no par; mesma silhueta de ilha; paleta por rota constante.
**EXCLUDES:** texto/logo por IA (letreiros nos paints = borrão neutro, lettering real é do
178/179/180); ruína sagrada da Ilha Central (GDD §5.4 — aqui nem aparece); herói solitário;
magia; destruição como sinônimo de conversão (Sede intacta, GDD §6.2).

### Prompt-brief completo — rascunho por cenário (modelo; trocar SUBJECT/paleta)

> **ROLE/PURPOSE:** rascunho de concept de ambiente p/ referência de modelagem (Insurgência).
> **SUBJECT (ex. Floresta-Convertido):** clareira com aqueduto de madeira restaurado, roda
> d'água girando, grupo de trabalhadores levando peças, cartazes de assembleia numa árvore.
> **VIEW:** câmera de gameplay (~terceira pessoa, 12 m de altura) — mesma do par Latente.
> **ART DIRECTION:** low-poly facetado, verde-água/terracota/cinza-pedra, luz de manhã difusa.
> **GAME-SCALE READ:** aqueduto e grupo legíveis a 5 m; placa ILHA-1 legível a 8 m.
> **TECHNICAL OUTPUT:** 16:9, pintura opaca sem UI.
> **LOCKS:** enquadramento do par, paleta da rota, ≥2 figuras em tarefa.
> **EXCLUDE:** **texto, letras, logo, marca d'água, assinatura**, herói isolado, magia/efeitos
> de energia, ruína épica, moldura de pôster.

## 3. Entregáveis (lista fechada)

10 PNGs 1920×1080 (síntese: loading + referência) + folhas de anotação (setas/legendas em camada
separada, fora do PNG final). Pares:

| Par | Latente (L) | Convertido (C) | `alt_text` (par, modelo) |
|---|---|---|---|
| 1 Floresta | `conceito_floresta_latente.png` — aqueduto quebrado, peças no chão, aviso CORP-1, guarda ao longe | `conceito_floresta_convertido.png` — aqueduto restaurado c/ água, cartaz COM-2, grupo coleta | "Mesma clareira duas vezes: à esquerda aqueduto quebrado com guardas; à direita aqueduto com água, grupo de trabalhadores e cartaz de assembleia." |
| 2 Montanha | alavancas neutras, neblina, placa estado 2 | alavancas acionadas em ordem, placa estado 5, bandeira terracota | "…mirante com três alavancas: estado latente com névoa e, convertido, alavancas travadas e bandeira hasteada." |
| 3 Cidade | praça com filas, alto-falante, quadro de horários CORP-P | praça com assembleia, faixa COM-F, barricada do Artesão | "…praça urbana: filas sob aviso oficial; convertida, assembleia com faixa e barricada." |
| 4 Industrial-Greve | máquinas operando, vapor, bandeira grafite | máquinas paradas por sabotagem, grupo negocia em roda, cartaz disputado | "…interior de fábrica: máquinas em ciclo; convertida, máquinas paradas e grupo em negociação." |
| 5 Delta-Mangue | posto de coleta vazio, ponte ausente, aviso CORP-2 | ponte provisória pronta, palafitas com comércio, estêncil de rota | "…margem de mangue: posto vazio sem ponte; convertido, ponte de tábuas, barca e troca em balança." |

## 4. Especificações técnicas

PNG sRGB 1920×1080 (≤2048² lado maior — GDD §14.1); anotações em camada .kra separada (fora do
pacote); crops p/ loading no 187 com zona segura de UI. Concepts **não** entram no cliente como
textura (são referência) — manifesto com `tipo: referencia`, fora do orçamento de módulo.

## 5. Caminho de produção

1. Capturas greybox dos 5 enquadramentos no cliente minimizado (ambiente 080–095).
2. Rascunhos por IA sobre as capturas (§2) **sem texto** → repintura em Krita.
3. Par produzido lado a lado (mesma base, pintura do estado C por cima) — garante o LOCK.
4. Revisão com modeladores dos blocos 080–110 (o concept vira alvo, não decoração).
5. Manifesto + arquivamento das anotações. Greybox = as capturas do passo 1.

## 6. Licença e proveniência (ação obrigatória)

- **Krita** GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING · free
  software **[EV]** https://www.krita.org/en/features/ . **Inkscape** (anotações/legendas):
  obra do criador **[EV]** https://inkscape.org/about/license/ · pt-BR
  https://inkscape.org/pt-br/sobre/licenciamento/ .
- Rascunhos por IA: **não** são entregável final; pintura final é obra humana registrada no
  manifesto (autor, data, ferramenta, declaração de uso de IA nos rascunhos descartados).
  Se um concept for encomendado a terceiro, cessão FOSS nos moldes do 182 §6/183 §6 é obrigatória
  antes do uso — [NV] até haver encomenda.
- Lettering dentro dos paints: proibido gerar; borrões neutros substituem letreiros (os reais
  vêm de 178–180). Fontes OFL só nas anotações: Archivo **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb · Oswald **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb .
- **WPA só moodboard** de composição histórica: PD por arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ·
  https://commons.wikimedia.org/wiki/Commons:Licensing (nunca embutir motivo WPA sem contexto).
- Manifesto §11 da síntese; marcar `estado: referencia` p/ não contar no orçamento do módulo.

## 7. Acessibilidade e localização

- Pares distinguíveis por atividade/símbolo, não só cor (placa 180 forma+número).
- `alt_text` de par p/ documentos/loading com leitor de tela; loading nunca carrega regra só
  na imagem (texto do 187 acompanha).
- Anotações pt-BR; glossário de termos de ilha na folha de anotação.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 10 PNGs 1920×1080; pares com enquadramento coincidente (sobreposição conferida).
- [ ] Zero texto legível de IA nos paints (letreiros = borrão); zero marca real.
- [ ] Cada par reconhecível como mesma ilha por revisor cego (3/3).
- [ ] Manifesto + declaração de IA/rascunho por arquivo; anotações arquivadas fora do pacote.

## 9. Riscos, alternativas e pendências [NV]

- Enquadramentos dependem do ambiente 080–095 (ainda greybox) — produzir em duas passadas:
  P1 com greybox, refino quando o ambiente travar.
- Paleta §13.3 é [HIPÓTESE] do GDD — concepts não podem canonizá-la sozinhos; decisão no 001.
- Alternativa barata: pares por screenshot anotado (sem pintura) até P1 fechar.
