# Concept: HUD consolidada dos gêneros para o Insurgência

- **Slug**: hud-consolidada-generos
- **Created**: 2026-12-12
- **Recommended option**: B — Base consolidada fatiada

## Options

### Option A — Correção mínima (P0/P1 apenas)

- **Sketch**: o jogo continua com a mesma tela do 072, mas sem os defeitos
  nomeados: a falha da sincronia aparece também quando o gás cai no mesmo
  tick da expiração; rótulos do mapa e texto do debug ganham contraste;
  o painel principal tem altura máxima legível (dica de teclas encurtada
  ou recolhível) sem cortar conteúdo a 720p/800px; docs e tasks voltam a
  descrever o código que existe.
- **Appetite**: small (budget, não estimativa).
- **Trade-offs**: ganha correção e leitura mínima com o menor risco; não
  ganha espaço, eventos nem prontidão — a rejeição de fundo (“mesma HUD”)
  permanece de pé, porque a arquitetura continua a mesma.
- **Rabbit holes**: reflow do painel principal interagindo com a geometria
  px-fixa vizinha; medição única de contraste para fechar a divergência
  4,29 vs ≥8,18:1 do debug.

### Option B — Base consolidada fatiada (recomendada)

- **Sketch**: além da Opção A, a tela primária passa a responder onde,
  quem está pronto e o que aconteceu: um minimapa schematic **sempre
  visível** derivado do estado do espelho (posição do jogador, controle
  das ilhas, marcadores dos objetivos atuais com forma+cor+rótulo); uma
  faixa superior de vitória/objetivos (ilhas, nós, alavancas) sempre
  legível; um feed transitório dos eventos que o sim já emite (gás,
  expulsão, sincronia iniciada, viradas de ilha, ponto esgotado), lido
  por cursor sem tocar o hash; slots das ações do jogador local com a
  recarga em barra (não só em ticks de texto); frames de presença/
  prontidão dos peers do espelho **rotulados como espelho/scaffold**;
  e clamp de escala (larguras/alturas fluidas nos painéis que hoje são
  px-fixos) para 800px não sobrepor. Entrega **fatiada em PRs
  sequenciais** dentro do teto revisável, cada fatia com captura
  antes/depois própria.
- **Appetite**: large (budget, não estimativa) — é o custo real dos itens
  DEFER 6+7 do assess 072 somados à Opção A; o fatiamento é parte do
  conceito, não um detalhe de execução.
- **Trade-offs**: é a única opção que fecha os critérios que os gêneros
  provaram (espaço persistente, vitória visível, eventos legíveis,
  prontidão) sem inventar rede/turnos; reaproveita nós/arestas do mapa
  atual e os campos públicos do espelho. Sacrifica: superfície em todas
  as âncoras disputa espaço a 1280×720 com a câmera fixa — o minimapa
  precisa **substituir** espaço do painel de texto, não somar sobre ele;
  frames de scaffold podem ser lidos como teatro se a rotulagem falhar.
- **Rabbit holes**: custo por frame do feed/minimapa (reconciliação por
  frame vs mutate-existing); sincronizar minimapa sem o early-out atual
  do mapa fechado; divergência de hash se o cursor de `sinais` drenar
  por engano; captura de estados interativos sem present-mode utilizável
  (exige readback headless versionável desde a primeira fatia).

### Option C — Superfície completa de gênero

- **Sketch**: tudo da Opção B mais customização persistente de escala/
  opacidade/posições, controles de pausa/velocidade de teste, lentes de
  mapa alternáveis e piso estendido de acessibilidade (narração,
  remapeamento, paleta para daltonismo).
- **Appetite**: large (budget, não estimativa) — teto superior ao da B.
- **Trade-offs**: entrega o pacote inteiro dos gêneros, incluindo o que o
  contraste de acessibilidade pede; mas cada item extra é um sistema novo
  (persistência+adaptador, widgets de entrada, superfície de pausa contra
  o acumulador de ticks) sem consumidor provado além do teste local.
- **Rabbit holes**: persistência sob `--locked` (dependência nova ou
  formato próprio); pausa/velocidade quebrando comparabilidade de hash do
  espelho; combinatória de lentes sem uso real; escopo explode o
  orçamento de ACR/capturas antes de qualquer ganho de jogabilidade.

### Do-nothing (avaliado e rejeitado na recomendação)

Manter o 072 como está: custo zero de construção, mas preserva os defeitos
P0 `[EV]`, a dependência de F1/`M` para vitória/eventos/espaço e a rejeição
repetida do operador — o comportamento observado que originou este ciclo.

## Recommendation

Recomendo a **Opção B — Base consolidada fatiada**, appetite **large**
com fatiamento obrigatório em fatias sequenciais entregáveis (cada uma ≤
teto revisável, com captura antes/depois e ACR próprias). É a menor opção
que responde à rejeição na sua causa (continuidade arquitetural texto-
primeiro), aplica os itens que a avaliação comparativa nomeou e que o 072
adiou por decisão própria (minimapa, callouts, frames), e se apoia só em
mecanismos já presentes ou provados: estado público do espelho, eventos
que o sim já emite, nós/arestas do mapa atual e helpers puros testáveis.
A Opção A é rejeitada como teto (não muda a arquitetura rejeitada) mas
entra inteira como **primeira fatia** da B. A Opção C é `DEFER` por item
no decide (customização persistente, pausa/lentes, narração/remapeamento).
O do-nothing é rejeitado: custo recorrente por sessão + P0s abertos.

## Out of Scope (for the recommended option)

- Rede real, matchmaking/lobby/5v5 e qualquer prontidão **remota** de
  aliado (frames = espelho local rotulado; liveness remoto segue `[NV]`).
- Customização persistente completa, narração, remapeamento total e
  paleta de daltonismo selecionável (piso de contraste/forma entra; o
  painel de opções não).
- Pausa/velocidade como controles de jogo; lentes de mapa de gênero.
- Câmera roaming/segunda câmera (`ViewportNode`), follow/zoom, fog-of-war
  (sem regra no GDD) e assets/sprites externos.
- Tocar o sim/hash (leitura do estado público apenas; `sinais` por cursor
  read-not-drain) e regras canônicas novas.

## Assumptions to Validate

- A1: o minimapa schematic persistente cabe a 1280×720 e 800×600
  **deslocando** o painel de texto (não somando a ele) sem cobrir a
  sincronia nem as ilhas — validar com captura em ambas as larguras.
- A2: o feed de `sinais` por cursor não altera `hash_estado()` nem vaza
  memória na sessão (cursor monotônico; strings sem tick usam o tick de
  leitura) — validar com teste no cliente + gate de hash existente.
- A3: frames do espelho rotulados como scaffold são aceitos como
  honestidade de escopo (não teatro) — validar no aceite do operador.
- A4: estados interativos novos são capturáveis por readback headless
  reproduzível a partir do head do PR (sem janela, sem cópia descartável
  não versionada) — pré-condição da primeira fatia; se inviável, a fatia
  correspondente nasce `[NV]` declarado, nunca com mock.
- A5: o custo por frame agregado (minimapa+feed+slots) permanece
  desprezível com n=3 peers locais — medir; se pesar, o specify fatia
  por custo antes de por superfície.
