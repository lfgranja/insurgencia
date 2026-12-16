# Spec — Camponês W: Ferramentas Agrícolas (088)

- **Feature**: 088-ferramentas-agricolas
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.5 Camponês W, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `198ee8d` (087 + consolidação pós-087 mergeados)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`. A lentidão da Carga
  (087) continua fator 0,85 — a resistência da Familiaridade só
  incide com a postura ativa no Delta.

## Requisitos

- **FR-088-1 — Ação e contrato**: token `ferramentas_agricolas` em
  `ACOES_PERMITIDAS` (22→23), ação pessoal **sem destino** (quinta
  exceção de `acao_exige_destino`, molde Fuga); custo 10 de Fôlego,
  recarga de 90 ticks (3 s), nível mínimo 2 (slot W no mapa
  Q1/W2/E3/R6), 1 aplicação por conjurador/tick. Recusas tipadas:
  `FerramentasEmRecarga` (novo) e `FolegoInsuficiente` (existente),
  espelhadas em `validar_ferramentas_agricolas` e no `aplicar_*`.
  **Adaptações declaradas**: troca **não** bloqueada por silêncio
  (troca física de ferramenta; fora de `acao_bloqueada_por_silencio`,
  como Escudo/Armadilha); execução instantânea no tick do comando.
- **FR-088-2 — Postura**: `postura: Option<PosturaAgricola>` no
  jogador (`None` no seed), alternando a cada ativação válida:
  None→`Enxada`→`Familiaridade`→`Enxada`…; postura exata e recarga
  persistem entre ticks e entram no hash ao fim do registro do
  jogador. Sinal `ferramentas_agricolas:<peer>:<enxada|familiaridade>`
  a cada troca aceita. Comandos recusados não alternam a postura nem
  avançam monotônicos.
- **FR-088-3 — Enxada**: ataque básico aplicado com a postura Enxada
  inflige lentidão de 60 ticks (2 s): no `atacar_forte`, à vítima
  jogadora (`lentidao_ticks` atribuído, molde Carga; **adaptação
  declarada**: o fator é o da Carga, −15%, não os −20% do GDD §10.5
  para a Enxada — a lentidão do jogador é um campo único compartilhado
  e os números do GDD são `[HIPÓTESE]`); no
  `atacar_pnj`, ao PNJ (`lentidao_ticks` novo no `Pnj`, mesmo valor
  atribuído, nunca acumulado). PNJ lento avança a cadência de ataque
  em 4 de cada 5 ticks — salto determinístico `(tick + id) % 5 != 4`
  em `fase_ataque_pnjs` (**adaptação declarada**: PNJ do protótipo não
  se desloca; sua única "velocidade" é a cadência). Decay de 1/tick
  da lentidão de PNJ na mesma fase dos demais contadores de PNJ.
  Atacante sem postura ou com Familiaridade não inflige a lentidão.
- **FR-088-4 — Familiaridade no Delta**: jogador com postura
  Familiaridade **a até 15 m de um Ponto de Coleta** (pontos só
  existem na Ilha Inferior — **adaptação declarada** na linha da
  Resiliência/069, já que o `sim` não tem geografia de ilha para
  jogadores) tem o limite por comando de `mover` multiplicado por
  1,25 na validação; sob lentidão própria, o fator passa de 0,85
  para 0,865 (+10% de resistência: 0,85 + 0,10×0,15). Fora do Delta
  ou sem a postura, limites inalterados (molde 087). Constantes
  `[HIPÓTESE]`/GDD §10.5.
- **FR-088-5 — Cliente**: tecla `O` (única letra livre: `C` é a coleta)
  agenda `ferramentas_agricolas`
  sem destino (espelho local confere nível ≥2, Fôlego ≥10 e recarga
  zerada antes de agendar); 10º slot da fileira com nome curto
  "Ferram." e rótulo dinâmico da postura corrente
  ("C Enxada"/"C Familiar."/recarga), helper puro na lib; largura da
  fileira recalculada para 10 slots (764px→novo valor, âncoras dos
  testes da lib atualizadas); rótulo do feed
  `ferramentas_agricolas:<peer>:<postura>` → "Ferramentas Agrícolas:
  Enxada"/"Familiaridade com o Terreno".
- **FR-088-6 — Estado/hash/servidor**: `postura` +
  `ferramentas_recarga_ticks` (jogador) e `lentidao_ticks` (PNJ)
  entram no hash canônico; testes de hash existente atualizados
  onde o formato muda. Servidor headless sem diff em produção
  (token, nível e dispensa de destino vêm das listas únicas do
  `sim`); contagem de contrato 22→23 nos testes do servidor (as
  ações com destino permanecem 18: o token novo dispensa destino).

## Fora do escopo

Ouro/itens, posturas adicionais, troca por silêncio, uso pelos bots
locais, velocidade contínua fora do limite por comando, barra 3D,
`A Revolta` (Camponês R) e demais habilidades da Fase 5.
