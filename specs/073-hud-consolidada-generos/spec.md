# Spec — HUD consolidada dos gêneros (ciclo 073)

- **Feature**: 073-hud-consolidada-generos
- **Origem**: assess `hud-consolidada-generos` (`decision.md` = `Verdict: go`, Opção B consolidada fatiada, appetite large)
- **Base**: `origin/dev` @ `cd7d06d` (ciclos 070+071+072 entregues)

## Problema (resumo)

A HUD atual responde sincronia/canalização/recursos, mas não responde sem
teclas onde estão jogador/objetivos, quem está pronto, qual é a vitória
nem o que acabou de acontecer — e carrega defeitos P0 nomeados (latch que
perde o gatilho same-tick, contraste do mapa/debug, truncamento a 720p).

## Requisitos

- **FR-073-1 — Latch de falha sem ponto cego**: a falha escalonada arma o
  latch de 45 ticks sempre que o sim aplica o gás — inclusive quando
  criação e consumo da memória escalonada caem no mesmo tick/batch não
  observado pelo cliente (critério: salto positivo da soma do gás de todos
  os jogadores fora de janela aberta). Expiração natural nunca arma.
  Decisão pura testada na lib.
- **FR-073-2 — Higiene de docs do 072**: `validate.md`/`converge.md`/`plan.md`
  do 072 passam a descrever a soma de gás de todos os peers; tasks do 072
  marcadas conforme o merge; contagens de teste conferidas com o head.
- **FR-073-3 — Contraste fechado**: todo rótulo primário ≥4,5:1 nominal por
  construção (mapa não-controlado idem, com fundo no rótulo ou texto claro
  sobre fundo escuro); texto do debug na mesma cor clara do principal.
- **FR-073-4 — Painel sem truncamento**: painel principal com altura
  máxima fluida; dica de teclas curta na tela primária (completa só no
  debug); nada primário cortado a 1280×720 nem sobreposto ao medidor
  (clamps por Percent). A 800×600 as superfícies se sobrepõem — limitação
  conhecida registrada na evidência, fora do aceite deste ciclo.
- **FR-073-5 — Minimapa persistente**: schematic sempre visível derivado
  do espelho (posição do jogador, peers, controle das ilhas, marcadores
  de objetivo atual), com forma+cor+rótulo por classe e sincronização por
  frame a partir do estado público do sim. O mapa `M` continua existindo.
- **FR-073-6 — Vitória na tela primária**: linha sempre visível com
  progresso (ilhas controladas, nós convertidos, alavancas) sem abrir F1.
- **FR-073-7 — Feed de eventos**: as strings de `sinais` do sim aparecem
  como feed transitório legível (último evento + fila curta), lidas por
  cursor **sem drenar/mutar** o VecDeque (hash preservado); mapeamento
  para rótulos pt-BR em helper puro testado.
- **FR-073-8 — Slots de ação com recarga**: fileira de slots das ações do
  jogador local que têm recarga no sim (escudo, análise, vandalismo,
  armadilha, coleta eficiente, fuga), cada um com tecla, nome e barra de
  recarga (cheia = pronta) + ticks restantes legíveis.
- **FR-073-9 — Frames do espelho rotulados**: molduras por peer do
  espelho local (nome, Vida/Fôlego em barra+número, estados gás/
  imobilizado/silenciado) identificadas como locais/scaffold do espelho —
  nenhum dado remoto é simulado.
- **FR-073-10 — Evidência reproduzível**: capturas antes/depois (base
  `cd7d06d` vs head) via Screenshot API em display virtual ou readback
  headless, versionadas em `docs/evidencias/ciclo-073-hud/`; passo que não
  puder ser capturado assim é marcado `[NV]` com o motivo — nunca mock.

## Fora de escopo

Rede/Lightyear/matchmaking; prontidão remota; customização persistente
(posições/escala/opacidade salvas), narração, remapeamento e paleta de
daltonismo; pausa/velocidade; lentes de mapa; segunda câmera/`ViewportNode`;
fog-of-war; assets externos; regras canônicas novas; tocar o sim/hash.

## Aceite

1. Sem F1/`M`: espaço (minimapa), vitória (faixa), eventos (feed),
   prontidão (slots+frames) e as 3 perguntas do GDD §12.1 respondíveis.
2. Zero contradição texto×medidor nos 4 estados + same-tick (helper +
   integração por inspeção de cadeia; visual onde capturável).
3. Zero rótulo primário <4,5:1 nominal; zero corte/sobreposição primária
   a 720p (800×600: limitação documentada na evidência).
4. `sinais` jamais drenado (cursor read-only; hash do sim inalterado —
   suíte do sim verde sem tocar `crates/sim`).
5. `./verify.sh` verde local e CI verde no head exato do PR; ACR ≤2
   rodadas sem blockers; screenshots before/after no corpo do PR.

## Restrições

Constituição/AGENTS (pt-BR, determinismo, pedantic deny, gate `--locked`
com fmt por último), GDD §12, Bevy 0.20.1 pinado, venue sem janela no
display do operador, R6 não executável (BF-007 — parar/escalar, nunca
simular issue), teto ~600 LOC revisáveis por fatia/PR.
