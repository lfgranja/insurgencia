# 161 — Pulso percussivo de trabalho (stems B) — briefing COM GATE explícito

| Campo | Valor |
|---|---|
| ID / arquivo | 161__pulso-percussivo-trabalho |
| Asset (pt-BR) | Camada percussiva de trabalho (martelo, bigorna, pá, remo, carga) em ritmo de tarefa, intensidades I0–I3 |
| Categoria | música |
| Onda de criação | bloco 160–166 |
| Prioridade | P1 |
| Depende de (IDs) | 160 (matriz); **decisão de GATE registrada (§9)**; gravações próprias ou encomenda (165) |
| Bloqueia (IDs) | 162 (células B de tensão), 163 (pulso final I3), 164 (só se módulo opcional ativo) |
| Impacto no jogador | identidade + imersão (ritmo do trabalho coletivo audível) |
| Esforço estimado | L — gravação de fontes reais + edição de loops rítmicos por ilha/função + QA de emenda |
| Estado no repo hoje | ausente — nenhum arquivo de áudio no cliente (síntese §0.2 [EV local]) |

> Termos: **stem B** (camada percussiva contínua, ver ID 160) · **loop** (trecho
> repetido sem emenda audível) · **onset** (ataque audível de cada batida).

## ⚠ GATE — leitura obrigatória antes de qualquer produção

O pulso percussivo **não está conforme** ao GDD §13.4 por si só. O §13.4 (lido na
íntegra, linhas 1061–1070 do GDD) exige: som diegético, nenhum arquivo de música
orquestral no MVP, recompensa da Propaganda = silêncio, estalo mecânico de 0,3 s
sem alerta musical. A síntese (§6) classifica o pulso como **zona cinzenta**:
"não-orquestral, mas trilha externa — exige **emenda explícita ao GDD §13.4** ou
módulo pós-MVP desligável".

**Este briefing NÃO autoriza produção.** Só duas saídas são legítimas, e uma delas
precisa estar **registrada por escrito** (ver §9) antes do primeiro take:

- **(A) Emenda ao GDD §13.4** — texto normativo novo (aprovado no ciclo SDD próprio) definindo o pulso como camada diegética admissível, seus limites (sem melodia-tema no MVP) e critérios de aceitação. Só então a camada B pode entrar no build padrão.
- **(B) Módulo pós-MVP desligável** — camada B fora do pacote MVP, entregue como módulo opcional (mesma regra de módulo da síntese §11: `modulos/<id>/`), **desligada por padrão**, sem tocar no `sim`/hash. O MVP permanece 100% conforme ao §13.4 sem ela.

**É vedada a "conformidade silenciosa"**: gravar, mixar ou embarcar o pulso
tratando-o como se já fosse diegético, sem (A) ou (B) registrados. Sem registro,
161 fica em estado **bloqueado por decisão** e a coluna B do ID 160 permanece `—`.

## 1. Objetivo e papel no jogo

Materializar, **se e quando o GATE for resolvido**, a camada B da síntese §6:
"martelo/bigorna/pá em ritmo de tarefa, intensidade I0–I3 por pulso de 30 s".
Papel: tornar audível o trabalho coletivo em curso (coleta, construção,
canalização) sem melodia nem orquestra — o ritmo nasce dos gestos que o jogador
vê. Liga-se às canalizações do sim (construir barricada/ponte, coletar, reparar)
e às animações de trabalho (ID 030s). Se ausente (fallback obrigatório): só
camadas A+C+D do ID 160 — o jogo continua completo e conforme ao §13.4.

## 2. Direção (visual/sonora/de conteúdo)

Timbre **de ferramentas sobre materiais**, nunca de palco: martelo sobre bigorna/
tábua, pá sobre terra, remo/carga no Delta, esteira no Industrial — sempre
sincronizável com o gesto visível no espelho local.

LOCKS:
- Zero melodia-tema, zero harmonia sustentada, zero orquestra — só onsets percussivos de trabalho.
- Intensidade por **densidade de onsets** (I1 esparso → I3 denso), não por volume bruto; fade de 2 s entre níveis (ID 160).
- Ciclo de referência de 30 s (900 ticks a 30 Hz) para o pulso de trabalho; loops editados em múltiplos desse ciclo.
- I0 obrigatório nos mesmos pontos da camada D (conversão, sabotagem concluída): o pulso **para** com o mundo.

EXCLUDES: bateria/kit eletrônico de biblioteca · tambor "folclórico genérico" sem
fonte/encomenda (ver ID 165) · qualquer loop CC BY-SA/NC/ND · marca d'água de
audible-ID de terceiros · gesto percussivo sem correspondente visual no sim.

## 3. Entregáveis (lista fechada)

Condicionados ao GATE (§9). Um arquivo por linha (`.ogg` runtime + master WAV fora do pacote):

1. `audio/pulso_floresta_I1.ogg`, `_I2.ogg` — pá/enxada/serra em ritmo de coleta e preparo do aqueduto.
2. `audio/pulso_cidade_I1.ogg`, `_I2.ogg` — passo de multidão operária + martelada de placa (só onde houver trabalho visível).
3. `audio/pulso_industrial_I1.ogg`, `_I2.ogg` — ciclo de máquina como metrônomo diegético (metal/vapor compassado), sem loop eletrônico.
4. `audio/pulso_delta_I1.ogg`, `_I2.ogg` — remo, carga/descarga, madeira de ponte.
5. `audio/pulso_central_I3.ogg` — único pico: convergência dos quatro pulsos no tick de autogestão (ver ID 163), se o GATE permitir I3.
6. Fichas de fonte por loop (manifesto §11 da síntese): sessão, fonte real, licença/cessão, hash, BPM efetivo, pontos de emenda.
7. `docs` de decisão do GATE (A ou B) — ver §9; sem este item, os itens 1–6 não existem.

## 4. Especificações técnicas

- Runtime OGG Vorbis, loops estéreo 128–160 kbps, masters WAV 48 kHz fora do pacote, pico ≤ −1 dBTP [EV — síntese §0.3/§5].
- Duração: múltiplos do ciclo de 30 s (30 s, 60 s); emenda em ponto de silêncio entre onsets, inaudível em 3 repetições.
- Intensidades I1/I2 por densidade (I3 só Ilha Central): cada nível é stem separado mixável (ID 160), cruzado por fade de 2 s [EV — síntese §6].
- Resposta a evento < 0,5 s para parar (I0) em conversão/sabotagem concluída, casada à redução de volume do §13.4 (<0,5 s [HIPÓTESE] no GDD).
- Fora do `sim`/hash [EV — síntese §6]. Orçamento dentro do teto de áudio §11.3 (síntese).

## 5. Caminho de produção

1. **GATE (bloqueante):** decisão (A) emenda ao §13.4 ou (B) módulo pós-MVP desligável — registrada em §9. Nada antes disto.
2. Sessão de foley de trabalho real (ferramentas e materiais do jogo), gravada pela equipe ou encomendada (protocolo do ID 165) — com cessão escrita das 4 camadas (ver §6).
3. Edição: quantizar onsets **ao gesto**, não ao metrônomo eletrônico; montar I1/I2 por densidade; testar emenda.
4. Alternativa de fonte licenciada (só CC0/CC BY por som, badge conferido): Freesound [EV — https://freesound.org/help/faq/], filtrando CC BY-NC; Commons só conteúdo livre [EV — https://commons.wikimedia.org/wiki/Commons:Licensing]. OGA **[NV]** (403 em 12/12/2026).
5. Greybox provisório: cliques de metrônomo **fora do pacote** (só em sessão de mix, nunca embarcados) até haver fonte final.
6. Mixagem segundo o ID 160; QA (§8).

## 6. Licença e proveniência (ação obrigatória)

- Gravação própria/encomenda: cessão **escrita** (Lei nº 9.610/1998, art. 49–50: transmissão só por contrato escrito; cessão sempre por escrito, com objeto/tempo/lugar/preço — texto oficial [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm]; autorização prévia e expressa para inclusão em produção audiovisual, art. 29, V [EV — mesma fonte; FAQ MinC https://www.gov.br/cultura/pt-br/assuntos/direitos-autorais/perguntas-frequentes/perguntas-frequentes , item 4]).
- Quatro camadas de direitos por gravação (partitura/composição, letra — n/a percussivo puro, interpretação, fonograma): todas livres ou cedidas [EV — Commons:Licensing (EN/PT-BR/FR), "scope of licensing" para gravação sonora: https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br , seção "Objetivo do licenciamento"].
- CC BY exige crédito apropriado + link + mudanças indicadas [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br]; CC0 dispensa pedido de autorização [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; BY-SA/NC/ND **fora** do pacote (síntese §0.4; ND proíbe loop/corte como adaptação [EV — FMA License Guide, https://freemusicarchive.org/License_Guide]).
- FMA: verificar licença **por faixa**; FMA-Limited fora [EV — mesma URL]. Preços Jamendo/Incompetech Standard **[NV]** sem captura primária datada (ver ID 160 §6) — e não transferem a forks.
- Direitos morais inalienáveis/irrenunciáveis (Lei 9.610, art. 27 [EV — planalto]) — cessão patrimonial **não** apaga crédito/integridade; registrar crédito coletivo conforme ID 165.
- Manifesto por arquivo + snapshot datado (`LICENSES/`) antes de copiar ao git (síntese §11).

## 7. Acessibilidade e localização

- Pulso nunca é único portador de informação: toda mudança I→I3 tem redundância visual + legenda quando for evento de Desafio (`[máquinas em ciclo]`, `[a multidão silencia por 2 s]` — §5.2 síntese).
- Interruptor de módulo (se opção B) acessível por teclado/gamepad com foco visível; desligar B não remove nenhuma informação de gameplay.
- pt-BR; termos estrangeiros glossados no material final (stem, loop, onset).

## 8. QA — critérios de aceitação (checáveis)

- [ ] **GATE registrado** (A ou B) com data e referência ao ciclo SDD — sem isto, reprovado automaticamente.
- [ ] Zero melodia/harmonia sustentada: revisão em audição cega por 2 ouvintes não envolvidos na edição.
- [ ] Emenda inaudível em 3 repetições; onsets casam com gesto visível (teste no cliente minimizado).
- [ ] I0 executa em conversão e sabotagem concluída em <0,5 s (medição/log do espelho local).
- [ ] Loudness pico ≤ −1 dBTP; Σ bytes dentro do teto §11.3; nenhum arquivo BY-SA/NC/ND no manifesto.
- [ ] Se (B): build MVP sem o módulo produz saída idêntica de hash de estado e nenhum stem B carrega por padrão (critério §13.4).

## 9. Riscos, alternativas e pendências [NV]

- **DECISÃO PENDENTE (bloqueante):** (A) emenda ao GDD §13.4 **ou** (B) módulo pós-MVP desligável. Registrar aqui: `Decisão de GATE 161: ___ Data: ___ Referência SDD/GDD: ___`. Enquanto vazio → produção proibida; fallback = coluna B `—` (ID 160).
- Risco de leitura como "trilha": mitigado por LOCKs de timbre/densidade e audição cega; se persistir, volta ao GATE.
- **[NV]** Custo/prazo de sessão de foley real e de encomenda (ID 165): não orçar sem proposta escrita.
- **[NV]** Preços Jamendo/Incompetech Standard sem fonte primária capturada — não usar como fonte do pulso sem licença transferível a forks.
- Alternativa segura ao GATE: reforçar camada C (one-shots de trabalho já previstos na síntese §5.1) sem camada contínua B.
