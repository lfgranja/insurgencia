# Spec — Agitador E: Espalhar Rumores (084)

- **Feature**: 084-espalhar-rumores
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.4 Agitador E)
- **Base**: `origin/dev` @ `c450406` (076–083 mergeados)
- **Preservado**: nenhuma ação existente muda; servidor valida o token novo pela lista única `ACOES_PERMITIDAS`.

## Requisitos

- **FR-084-1 — Ação e contrato**: token `espalhar_rumores` em
  `ACOES_PERMITIDAS` (19→20), com destino obrigatório; custo 30 de
  Fôlego, alcance 10m do conjurador ao destino, recarga de 480 ticks,
  nível mínimo 3, 1 aplicação por conjurador por tick. Recusas tipadas:
  destino ausente/longe/sem PNJ ativo na área (`DestinoInvalido`),
  Fôlego insuficiente e recarga (`RumoresEmRecarga` novo).
  **Adaptação declarada**: a execução de 0,5s do GDD é omitida (molde
  instantâneo da Análise, como as demais instantâneas do protótipo).
- **FR-084-2 — Confusão em área**: PNJs **ativos** a ≤5m do destino
  recebem `confuso_ticks` atribuído (não somado): 120 comum, 60 elite
  (campo novo `elite: bool` em `Pnj`, default `false` nos seeds atuais).
  Decay de 1/tick na fase pré-`fase_skills`, junto às marcas/recargas.
- **FR-084-3 — PNJs confusos não atacam jogadores**: em
  `fase_ataque_pnjs`, PNJ com `confuso_ticks > 0` ataca o outro PNJ ativo
  mais próximo a ≤2m (desempate por distância, depois menor `id`) com
  `DANO_ATAQUE_PNJ`; sem PNJ em alcance, não causa dano e **nunca**
  alterna para um jogador. Via `aplicar_dano_a_pnj`, vítima marcada pela
  Análise sofre o bônus de 25% ([HIPÓTESE] herdada, declarada).
  Expirada a confusão, volta ao alvo-jogador.
- **FR-084-4 — Serialização**: `rumores_recarga_ticks` (Jogador) e
  `confuso_ticks`+`elite` (Pnj) entram no hash canônico ao fim de cada
  registro; mundos sem PNJs/jogadores afetados mantêm comportamento.
- **FR-084-5 — Superfície no cliente**: tecla `Z` lança a ação no PNJ
  ativo mais próximo a ≤10m do jogador local (molde da análise); 7º slot
  da fileira de ações (`Z Rumores`) com a largura da fileira atualizada
  no helper vertical (596px de layout). Sem a ação, HUD idêntica.

## Fora de escopo

Defensores de elite semeados (só o campo/decay 2s), Greve Geral (R),
panfletagem de Súditos (Discurso Inspirador), silêncio bloqueando a ação
(molde da análise, que também não bloqueia), rede, dependências novas.

## Aceite

1. Testes no `sim`: área marca 120 (elite 60) e fora-do-raio 0; custo/
   recarga/alcance/nível recusam sem consumir monotônicos; não acumula;
   fase de ataque confusa fere o vizinho PNJ (−8) e nunca o jogador,
   com desempate por id e expiração; hash cobre os campos novos.
2. Regressões das alavancas (081), do harness de bots (077/080) e do
   `verify.sh` verdes; servidor aceita o token via linha stdin.
3. Captura headless sem janela com `--bots`/debug mostrando o estado
   (cones confusos ou o evento), ou `[NV]` visual declarado com a prova
   estrutural dos testes.
4. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
