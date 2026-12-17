# Spec — Intelectual Q: Discurso Inspirador (092)

- **Feature**: 092-discurso-inspirador
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.2 Intelectual Q, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `3487783` (091 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`. O limite de `mover` do
  088/091 mantém seus fatores; o moral multiplica por cima.

## Requisitos

- **FR-092-1 — Ação e contrato**: token `discurso_inspirador` em
  `ACOES_PERMITIDAS` (25→26), ação pessoal **sem destino** (6ª exceção
  de `acao_exige_destino`); custo 25 de Fôlego, recarga de 240 ticks
  (8 s), nível mínimo 1 (slot Q), bloqueada por silêncio, 1 aplicação/
  conjurador/tick. Recusas tipadas: `DiscursoEmRecarga` (nova) e
  `FolegoInsuficiente` (existente), espelhadas em
  `validar_discurso_inspirador` e no `aplicar_*`.
- **FR-092-2 — Moral**: ao conjurar, `moral_ticks = 120` é **atribuído**
  (nunca acumulado; reaplicação não soma) ao conjurador e a cada jogador
  da mesma `equipe` a ≤`ALCANCE_DISCURSO_M` (8 m), e `Sudito.moral_ticks
  = 120` a cada Súdito a ≤8 m. Decay de 1/tick em
  `avancar_discurso` (fase pré-`fase_skills`): para jogadores a moral vale do
  tick do cast até +119 (120 aplicações incluindo o cast); para Súditos os
  +1 de propaganda ocorrem em até 120 ticks seguintes ao cast (assimetria de
  convenção registrada pela ACR). Sinal
  `discurso_inspirador:<peer>`.
- **FR-092-3 — Movimento**: jogador com `moral_ticks > 0` tem o limite
  por comando de `mover` multiplicado por `FATOR_MORAL_MOVIMENTO`
  (1,2), aplicado **após** os fatores de lentidão/Familiaridade do
  ramo existente. **Adaptação declarada**: o bônus de velocidade de
  ataque do GDD não existe no protótipo (não há cadência de ataque de
  jogador), então só o movimento é concedido.
- **FR-092-4 — Súditos**: Súdito com `moral_ticks > 0` avança
  `propaganda_ticks` em +1 por tick além do avanço normal
  (`avancar_discurso`, no tick). **Adaptação declarada**: o GDD
  faz Súditos largarem o ataque e panfletarem; no `sim` não há ataque
  de Súdito a estruturas, então panfletar = conversão acelerada.
- **FR-092-5 — Cliente**: tecla `Digit3` agenda o token sem destino
  (espelho confere nível ≥1, Fôlego ≥25 e recarga antes de agendar);
  13º slot `3 Discurso` com fração de recarga; fileira recalibrada para
  13 slots (compacto 56/4/792 layout → 617,8px físicos ≤ 640; normal
  76/8/1100), com fonte compacta de 13px nos rótulos; rótulo do feed
  `discurso_inspirador` → "Discurso Inspirador: moral concedida".
- **FR-092-6 — Estado/hash/servidor**: `discurso_recarga_ticks` e
  `moral_ticks` (jogador) e `moral_ticks` (Súdito) entram no hash
  canônico; servidor headless sem diff em produção; contagens de
  contrato 25→26 e 20 com destino (26 − 6 exceções) nos testes do
  servidor.

## Fora do escopo

Velocidade de ataque, itens/Ouro, visão, Súditos como combatentes,
empilhamento de morais de vários Intelectuais (atribui, não soma), uso
pelos bots locais, `Ouro`, demais habilidades da Fase 5.
