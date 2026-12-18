# 162 — Camada de tensão e contestação (componentes diegéticos de estado)

| Campo | Valor |
|---|---|
| ID / arquivo | 162__camada-tensao-contestacao |
| Asset (pt-BR) | Componentes sonoros contínuos e pontuais que sinalizam ilha Contestado/Reconvertido e disputa (alarmes, multidão, máquinas forçadas) |
| Categoria | música |
| Onda de criação | bloco 160–166 |
| Prioridade | P1 |
| Depende de (IDs) | 160 (matriz I0–I3); 152–155 (beds base); 161 só para células B (se GATE permitir); SFX 140s (alarmes) |
| Bloqueia (IDs) | 163 (disputa da Ilha Central herda estes componentes) |
| Impacto no jogador | legibilidade de gameplay (contestado audível antes de visto) |
| Esforço estimado | M — curadoria/gravação de componentes + regras de entrada/saída por estado |
| Estado no repo hoje | ausente — nenhum áudio no cliente (síntese §0.2 [EV local]) |

> Termos: **stem** (ID 160) · **bed** (leito ambiente) · **one-shot** (som curto por evento).

## 1. Objetivo e papel no jogo

Dar corpo contínuo à tensão quando a ilha muda de modo: entrada do **segundo
aliado** na Floresta dispara alarme de segurança (§13.3 do GDD); multidão e
alto-falante sobem na Cidade Contestado; máquinas forçam ciclo no Industrial;
Delta Contestado ganha rangidos e vozes de disputa. É a camada que, junto a A
(bed) e C (one-shots), realiza a coluna "Contestado" da matriz do ID 160 — sem
sting orquestral, sem tema de "batalha" (vedado pelo §13.4).

Se ausente: contestação só se lê por visual/HUD (placa-obelisco); fallback
aceitável para o MVP, mas perde-se a leitura sonora antecipada ("ouvir a ilha
antes de chegar"), que é o ganho central do ID 160.

## 2. Direção (visual/sonora/de conteúdo)

Tensão **de lugar e de gente**, nunca de partitura: alarme de instalação,
multidão que engrossa, metal forçado, negociação que vira disputa — fontes já
previstas na tabela de elementos sonoros do GDD §13.3 (síntese §5.1, linha
"Desafios"/"Ambientes").

LOCKS:
- Entrada/saída por fade de 2 s (ID 160); saída abrupta só no evento "máquinas param" (D).
- Máx. 2 camadas contínuas por ilha (A + componente de tensão; B conta na soma se existir).
- Nível I2 estável no Contestado; I3 reservado a evento instantâneo (ex.: início da janela de sincronia), nunca sustentado.
- Mesmos componentes, avessos: Reconquistada usa o alarme **distante** da conversão (síntese §5.1), Convertida resolve em I1 + ducking.

EXCLUDES: riser orquestral/drone eletrônico · batimento cardíaco de filme ·
percussão de trailer · alarme com melodia identificável protegida · qualquer
fonte sem licença por item conferida.

## 3. Entregáveis (lista fechada)

1. `audio/tensao_floresta_alarme_loop.ogg` — alarme de instalação em loop contido (I2), 45–60 s.
2. `audio/tensao_cidade_multidao_loop.ogg` — multidão + fragmentos de alto-falante ininteligíveis (pt-BR gravado, ver §5), 45–60 s.
3. `audio/tensao_industrial_forca_loop.ogg` — máquina em ciclo forçado (metal/vapor), 45–60 s.
4. `audio/tensao_delta_disputa_loop.ogg` — rangidos, vozes de negociação/disputa, madeira sob tensão, 45–60 s.
5. `audio/tensao_reconquista_campainha.ogg` — toque distante de reconquista (one-shot, reutilizável 163).
6. Tabela de gatilhos estado→componente (Latente/Preparado/Ativo/Contestado/Reconvertido × 4 ilhas), casada às legendas-modelo da síntese §5.2.
7. Fichas do manifesto por arquivo (licença/SPDX/URL/hash) — §6.

## 4. Especificações técnicas

- OGG Vorbis; loops estéreo 128–160 kbps; one-shots mono 96–128 kbps; pico ≤ −1 dBTP; masters WAV fora do pacote [EV — síntese §0.3/§5].
- Fade de entrada/saída 2 s; ducking de conversão 2 s (D) tem prioridade sobre qualquer componente de tensão [EV — síntese §6/§5.1].
- Tetos: pacote ≤25 MB / cliente ≤100 MB; áudio ≤4,0/14 MB [EV — síntese §11.3/GDD §14.1].
- Cruzamento por volume, sem plugin novo; fora do `sim`/hash [EV — síntese §6].
- Gravação de vozes/multidão em pt-BR (multidão estrangeira de biblioteca não é "neutra") [EV — síntese §5.1].

## 5. Caminho de produção

1. Matriz de estados do ID 160 → componentes por ilha (tabela de gatilhos, item 6 dos entregáveis).
2. Fonte por componente, nesta ordem de preferência: (a) gravação própria/encomenda (ID 165) com cessão escrita; (b) download CC0/CC BY por item (Freesound/Commons) com badge e snapshot; (c) composição CC0 de componentes já baixados nos IDs 152–155.
3. Edição de loops 45–60 s com emenda em silêncio; alarme da Floresta e Industrial a partir das 2 fontes CC0 já indicadas na síntese §5.1 (auditar arquivo a arquivo).
4. Greybox: bed da ilha com ganho modulado por estado (sobe no Contestado) — já entrega leitura parcial sem arquivo novo.
5. Mixagem ID 160 + legendas §7; QA §8.

## 6. Licença e proveniência (ação obrigatória)

- Por item, nunca por "pacote": Freesound só CC0/CC BY (excluir BY-NC) [EV — https://freesound.org/help/faq/]; Commons só conteúdo livre irrevogável com derivados/comercial [EV — https://commons.wikimedia.org/wiki/Commons:Licensing ; PT-BR https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br ; FR https://commons.wikimedia.org/wiki/Commons:Licensing/fr].
- FMA por faixa; FMA-Limited e NC/ND fora; BY-SA fora do pacote (derivados viram SA) [EV — https://freemusicarchive.org/License_Guide ; síntese §0.4]. Deeds: BY exige crédito+link+mudanças [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br]; CC0 livre sem autorização [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; BY-SA CompartilhaIgual [EV — https://creativecommons.org/licenses/by-sa/4.0/deed.pt-br].
- Gravação própria: autorização prévia expressa p/ inclusão audiovisual (Lei 9.610/1998, art. 29, V) e cessão escrita (arts. 49–50) [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm ; FAQ MinC https://www.gov.br/cultura/pt-br/assuntos/direitos-autorais/perguntas-frequentes/perguntas-frequentes].
- OGA **[NV]** (403 em 12/12/2026). Preços Jamendo/Incompetech Standard **[NV]** sem captura primária datada (ID 160 §6).
- Quatro camadas por gravação conferidas (composição/letra/interpretação/fonograma) [EV — Commons PT-BR, seção de gravação sonora].
- Snapshot datado + manifesto antes do git (síntese §11).

## 7. Acessibilidade e localização

- Cada entrada de Contestado tem legenda equivalente na 1ª ocorrência e redundância visual (placa-obelisco forma+número, nunca só cor): ex. `[alarme — segundo aliado na ilha]`, `[multidão em disputa]`, `[máquinas forçadas]`.
- Componentes contínuos nunca mascaram legendas de eventos C (prioridade de mixagem ao one-shot legendlado).
- pt-BR; vozes de multidão ininteligíveis gravadas em pt-BR com glossário no manifesto (síntese §5.1).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Transição Latente→Contestado audível como mudança de estado **sem** olhar para o HUD (teste cego com 2 pessoas, cliente minimizado).
- [ ] Fade 2 s sem clique em entrada/saída; emenda de loop inaudível em 3 repetições.
- [ ] Ducking de conversão (2 s) e "máquinas param" vencem qualquer componente de tensão (medição por log de mix).
- [ ] Pico ≤ −1 dBTP; Σ bytes no teto §11.3; manifesto completo por arquivo, zero BY-SA/NC/ND.
- [ ] Legenda presente para cada componente contínuo na primeira entrada por estado/ilhas.

## 9. Riscos, alternativas e pendências [NV]

- **Células B dependem do GATE do ID 161**: sem decisão, tensão usa só A+C (fallback válido, matriz do ID 160 já prevê).
- Alarme em loop pode virar irritante/fadiga: mitigar com I2 contido e variação de fase; validar em sessão longa **[NV]** (sem medição de fadiga ainda).
- **[NV]** Arquivos CC0 exatos não auditados item a item (inventário pós-download, síntese §13.4) — não prometer fonte específica sem ficha.
- **[NV]** Silêncio de Reconversão instantânea (reverter estado) não definido no GDD além da legenda: pendência de design — não inventar sting.
