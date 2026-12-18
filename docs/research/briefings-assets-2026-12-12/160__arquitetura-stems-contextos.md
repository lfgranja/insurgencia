# 160 — Arquitetura de stems por contexto (matriz contexto × camada × intensidade I0–I3)

| Campo | Valor |
|---|---|
| ID / arquivo | 160__arquitetura-stems-contextos |
| Asset (pt-BR) | Arquitetura de camadas sonoras adaptativas por contexto de jogo (documento-matriz + regras de mixagem) |
| Categoria | música |
| Onda de criação | bloco 160–166 |
| Prioridade | P0 |
| Depende de (IDs) | 152–155 (beds diegéticos por ilha — downloads/gravações próprios, NÃO duplicados aqui); 140–157 (SFX/one-shots e legendas); §6 da síntese; GDD §13.4 |
| Bloqueia (IDs) | 161, 162, 163, 164, 166 |
| Impacto no jogador | legibilidade de gameplay (estado da ilha audível sem olhar) + imersão |
| Esforço estimado | M — matriz, regras de intensidade e QA de mixagem; nenhum áudio novo é gravado/baixado neste ID |
| Estado no repo hoje | ausente — categoria áudio/música integralmente vazia no cliente atual (síntese §0.2 [EV local]) |

> Termos: **stem** (trilha separada de uma mesma cena sonora, mixável sozinha) ·
> **bed** (leito ambiente contínuo em loop) · **one-shot** (som curto disparado por
> evento) · **ducking** (abaixamento temporário de uma camada quando outra entra) ·
> **loop** (trecho que se repete sem emenda audível).

## 1. Objetivo e papel no jogo

Definir **uma** arquitetura única de camadas para toda a sonoridade do jogo, de modo
que 161 (pulso), 162 (tensão), 163 (Ilha Central) e 164 (menu/pós-partida) sejam
instâncias desta matriz — não inventem sistemas paralelos. Este ID não baixa nem
grava beds: os arquivos de ambiente por ilha pertencem aos IDs 152–155 e às linhas
"Ambientes (loop)" da síntese §5.1; aqui entra só a **regra de combinação**.

Camadas (terminologia da síntese §6):

| Camada | Conteúdo | Natureza |
|---|---|---|
| **A** | Bed diegético por ilha (room tone: som ambiente do lugar) + embarque | Arquivo loop 45–60 s |
| **B** | Pulso percussivo de trabalho (martelo/bigorna/pá em ritmo) | Arquivo loop — **sob GATE (ID 161)** |
| **C** | One-shots de contexto (alarme, cliques, partida/parada de máquina, estalo) | Arquivos curtos, mono |
| **D** | Silêncios e ducking (conversão, parada de sabotagem) | **Mixagem, não arquivo** |

Intensidades (escala de projeto, avaliada no pulso de 30 s da síntese §6):

- **I0 — silêncio intencional:** camada desligada ou ducking total; é a "recompensa" canônica (conversão por Propaganda, §13.4 do GDD).
- **I1 — base:** presença baixa contínua; informa o lugar sem competir com SFX.
- **I2 — presença:** camada sobe e ganha detalhe rítmico/textural; estado da ilha muda de modo audível.
- **I3 — pico curto:** máximo de camadas/detalhe por poucos segundos (evento instantâneo); volta a I1/I2 sem fade longo.

Regra de ouro (síntese §6): cruzamento entre stems **por volume** (fade de 2 s,
padrão do exemplo oficial do Bevy) — sem plugin novo; áudio é **apresentação do
cliente**, nunca entra no `sim`/hash determinístico.

## 2. Direção (visual/sonora/de conteúdo)

Sonoridade materialista e diegética (§13.4 do GDD): máquinas, multidão, passos,
papel, gás, metal — nascidos dentro do mundo, não trilha externa. Nenhum arquivo
de música orquestral no MVP (critério de aceitação do §13.4).

LOCKS (não mudam entre variantes):
- Máx. **2 camadas contínuas por ilha** ao mesmo tempo (A + B quando B existir), para legibilidade e orçamento.
- Toda transição de intensidade é fade de volume (2 s), nunca corte seco — exceto eventos I3 do tipo "máquinas param" (camada D).
- Silêncio (I0/D) é estado válido e legível: veículo da conversão por Propaganda e da parada de sabotagem.
- Nenhuma camada B entra em build MVP sem o GATE do ID 161 resolvido e registrado.

EXCLUDES: orquestra/tema melódico épico no MVP · percussão "genérica de biblioteca"
sem fonte diegética · sons com assinatura de marca real · qualquer arquivo que
exija licença paga não transferível a forks (ver §6).

## 3. Entregáveis (lista fechada)

Este ID entrega **documento + matriz executável**, nenhum `.ogg` novo:

1. `160__arquitetura-stems-contextos.md` (este arquivo) — matriz abaixo aprovada.
2. Tabela de roteamento contexto→camadas→intensidade (matriz §1/§4 deste arquivo), com dono por célula (ID responsável).
3. Lista fechada de gatilhos de mixagem (eventos do espelho local que mudam I0–I3), um por linha, casada aos eventos já legendlados em §5.2 da síntese.
4. Orçamento de vozes simultâneas por contexto (água-teto de camadas contínuas + teto de one-shots), conferido contra o teto de áudio da síntese §11.3 (4,0 MB pacote / 14 MB cliente).
5. Checklist de QA de loops (emenda inaudível em 3 repetições) aplicado às células A dos IDs 152–155 — sem baixar substitutos.
6. Registro da decisão do GATE do ID 161 (ponteiro para o arquivo de decisão; ver §9).

## 4. Especificações técnicas

- Formato de runtime: **OGG Vorbis** (master WAV arquivado fora do pacote) [EV — síntese §0.3, `AudioLoader` do Bevy 0.20.1].
- Loops (camadas A/B): estéreo 128–160 kbps, 45–60 s (A) / múltiplo de ciclo de trabalho (B, ver ID 161), pico ≤ −1 dBTP [EV — síntese §5].
- One-shots (camada C): mono 96–128 kbps [EV — síntese §5].
- Fade de cruzamento: 2 s por volume [EV — síntese §6]; ducking de conversão: vozes de combate a zero por 2 s [EV local — síntese §5.1/GDD §13.4].
- Áudio fora do `sim` e do `hash_estado()` [EV — síntese §6]: nenhum stem entra no determinístico.
- Orçamento: áudio OGG ≤ 4,0 MB (pacote ≤25 MB) / ≤14 MB (cliente ≤100 MB) [EV — síntese §11.3, tetos do GDD §14.1].

### Matriz contexto × camada × intensidade (normativa deste ID)

Legenda: `—` camada desligada · `I0–I3` intensidade-alvo · dono entre parênteses.

| Contexto (estado) | A bed diegético | B pulso (GATE 161) | C one-shots | D silêncio/ducking |
|---|---|---|---|---|
| Embarque (pré-partida) | I1 (152–155) | — | cliques UI (140s) | — |
| Floresta — Latente | I1 (152) | I1 se houver trabalho canalizado visível | passos, alarme ao 2º aliado (162) | — |
| Floresta — Preparado/Ativo | I2 pelas janelas de alavanca (240t) | I2 durante canalizações | clique de alavanca, tríade 1-2-3 (153/5.1) | reset de alavanca = I0 breve (C) |
| Floresta — Contestado | I2 + componentes de tensão (162) | I2 | alarme de segurança | — |
| Floresta — Convertido | I1 | I1 | sino/apito de estrutura (gravar, 5.1) | swell de conversão → ducking 2 s (D) |
| Cidade — Latente/Preparado | I1 multidão abafada (153) | — (sem trabalho rítmico próprio) | alto-falante, passos em calçamento | — |
| Cidade — Ativo (sincronia) | I2 | I2 só na janela de 150t com ≥1 sinalizador | cliques 1/2/3 + confirmação | falha de sincronia → gás (163/162), sem sting |
| Cidade — Contestado | I2 (multidão sobe) | I2 | cliques de placa ao sincronizar | — |
| Cidade — Convertido | I1 | I1 | papel de propaganda | silêncio de conversão 2 s (D) |
| Industrial — Latente/Preparado | I1 máquinas em ciclo (154) | I1 (ciclo de máquina é diegético) | vapor, metal | — |
| Industrial — Sabotagem em curso | I2 → **0 ao concluir** | I2 até o corte | partida/parada, válvula | **I0 total da camada A** ("máquinas param", legenda-modelo §5.2) |
| Industrial — Contestado | I2 + alarme distante (2 fontes CC0, 5.1) | I2 | alarme | — |
| Industrial — Convertido | I1 (máquinas retomam em ritmo de trabalho) | I1–I2 | assentamento final | — |
| Delta — Latente/Ativo | I1 água rasa/madeira (155) | I1 (carga/remo) | vozes de negociação | — |
| Delta — Contestado | I2 | I2 | rangidos, splashes | — |
| Delta — Convertido | I1 | I1 | — | silêncio quando a Propaganda converte (GDD §13.3) |
| Ilha Central — disputa dos Nós | I2 (camadas das ilhas vizinhas audíveis) | I2 | cliques de placa, alarmes | — |
| Ilha Central — autogestão (pulso final) | I2→I3 curto no tick do pulso (900t/30 s) | I3 só no pulso, se GATE permitir | sino + bandeiras + papéis no mesmo tick (163) | pós-pulso: retorno a I1, nunca fanfarra |
| Qualquer ilha — jogador em canalização interrompida | mantém | mantém | **estalo 0,3 s** (C) | — |
| Pós-partida / créditos | — (MVP) | camada musical só no módulo opcional (164) | — | — |

## 5. Caminho de produção

1. Aprovar esta matriz (revisão de direção sonora) — sem áudio novo.
2. Cruzar cada célula A com os entregáveis dos IDs 152–155; célula órfã vira pendência em §9, **nunca** download substituto neste ID.
3. Extrair a lista de gatilhos de mixagem dos eventos do espelho local do cliente e das legendas-modelo da síntese §5.2.
4. Implementar roteamento por volume no cliente (fade 2 s), sem tocar no `sim`.
5. Greybox provisório: bed único repetido nas 4 ilhas + fades; final só após 152–155 + decisão do GATE (161) e, se aplicável, encomendas (165).
6. QA (§8) em cliente minimizado nos 12 estados de ilha (4 ilhas × Latente/Preparado/Ativo/Contestado/Convertido/Reconvertido onde aplicável).

## 6. Licença e proveniência (ação obrigatória)

Este ID não adquire áudio; rege as aquisições alheias:

- Fontes admissíveis p/ camadas A/C: Freesound **por som**, só CC0/CC BY (badge por som; excluir CC BY-NC) [EV — Freesound FAQ, https://freesound.org/help/faq/ : "zero (cc0)… attribution (by)… attribution noncommercial (by-nc)"; uso legal depende da licença de cada arquivo].
- Commons: só conteúdo livre nas condições da política — licença livre, irrevogável, com republicação/derivados/comercial permitidos; NC/ND/fair-use **fora** [EV — Commons:Licensing EN https://commons.wikimedia.org/wiki/Commons:Licensing ; PT-BR https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br ; FR https://commons.wikimedia.org/wiki/Commons:Licensing/fr].
- FMA: licença **por faixa** na página da faixa; FMA-Limited (download-only) fora; BY-SA/NC/ND fora do pacote por política do projeto (síntese §0.4/§6) [EV — FMA License Guide, https://freemusicarchive.org/License_Guide : "Find the specific CC licence conditions on the song page"; "FMA-Limited Licence: Download Only… No video, no redistribution"].
- CC BY 4.0 exige crédito apropriado + link + indicação de mudanças [EV — deed PT-BR https://creativecommons.org/licenses/by/4.0/deed.pt-br]; CC0 permite copiar/modificar/distribuir/comercial sem pedir autorização [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; CC BY-SA impõe CompartilhaIgual nas contribuições derivadas [EV — https://creativecommons.org/licenses/by-sa/4.0/deed.pt-br] → **rejeitar BY-SA no pacote** (síntese §0.4).
- OpenGameArt: fetch direto retornou **403** em 12/12/2026 → qualquer item OGA é **[NV]** até reabrir por canal permitido (síntese §0.4).
- Preços Jamendo Licensing / Incompetech Standard: **[NV]** — páginas primárias existem (https://licensing.jamendo.com/en/pricing ; https://incompetech.com/music/royalty-free/licenses/) mas os valores não renderizaram no fetch direto de 12/12/2026; **não orçar** sem captura datada da página primária. Ambas as assinaturas pagas não transferem ao fork (síntese §0.4) → fora do pacote.
- Manifesto (§11 da síntese) por arquivo: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{…}` + snapshot datado em `LICENSES/` **antes** da cópia para o git.

## 7. Acessibilidade e localização

- Todo evento de Desafio de Ilha tem som diegético + **legenda textual** (§13.4/GDD; §5.2 síntese): `[alavanca — 1 de 3]`, `[sincronia — 2 participantes]`, `[máquinas param]`, `[a multidão silencia por 2 s]`.
- Desligar o áudio **não remove informação**: estado/I-nível tem redundância visual (placa-obelisco forma+número, contador N/3) — nunca só cor.
- Intensidade I0–I3 nunca é o único canal de informação de gameplay.
- pt-BR com termos estrangeiros glossados na 1ª ocorrência no material final (stem, bed, loop, ducking — glossados no cabeçote deste briefing).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Matriz aprovada célula a célula; cada célula A aponta para ID 152–155 existente ou pendência explícita.
- [ ] Nenhum `.ogg` novo criado/baixado por este ID (git status limpo fora deste `.md`).
- [ ] Fades de 2 s audíveis sem clique em todas as transições I↔I; emenda de loop inaudível em 3 repetições por bed.
- [ ] Pico ≤ −1 dBTP medido (`loudnorm`/`ebur128`) em cada loop; Σ bytes de áudio ≤ teto §11.3.
- [ ] Conversão e parada de sabotagem executam ducking/I0 por **mixagem** (nenhum arquivo "silêncio.ogg").
- [ ] Nenhum stem B presente em build MVP sem registro do GATE (ID 161 §9).
- [ ] Legenda textual presente para cada gatilho I3 e cada I0 intencional.

## 9. Riscos, alternativas e pendências [NV]

- **Âncora do sim **[NV]**:** constantes de ciclo (ex.: pulso 900t) lidas da síntese/GDD; reconciliar árvore (§0.1 síntese) antes de casar fades a ticks.
- **GATE do pulso (ID 161) sem decisão** → coluna B inteira fica `—` (fallback conforme §13.4); matriz continua válida.
- **Beds 152–155 atrasados** → greybox de bed único; risco: ilhas indistinguíveis por som (aceitável só como provisório).
- **[NV]** Preços/escopo exatos de Jamendo/Incompetech Standard e qualquer preço de encomenda: não citar sem fonte primária datada.
- **[NV]** Limite fino de vozes simultâneas sem artefato na 0.20.1: validar em smoke minimizado antes de fixar teto numérico.
