# Spec — Intelectual R: Plano Mestre (094)

- **Feature**: 094-plano-mestre
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.2 Intelectual R, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `1b1b3b0` (093 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`.

## Requisitos

- **FR-094-1 — Ação e contrato**: token `plano_mestre` em
  `ACOES_PERMITIDAS` (27→28), destino obrigatório no ponto de um Nó a
  ≤25 m (`ALCANCE_PLANO_M`); custo total de 40 de Fôlego debitado em
  duas metades (20 no início, 20 no completion), recarga de 2700 ticks
  (90 s), nível mínimo 6, bloqueada por silêncio, 1 aplicação/conjurador/
  tick. Recusas tipadas: `PlanoEmRecarga` (nova), `DestinoInvalido`,
  `FolegoInsuficiente`, `AcaoBloqueada` (morto).
- **FR-094-2 — Canalização**: inicia fixando `plano_no_alvo` e zerando
  `plano_ticks`; `avancar_planos` (no tick) incrementa 1/tick enquanto o
  alvo não é convertido, e o jogador está vivo, não silenciado e a ≤25 m.
  `TICKS_PLANO = 90` (3 s). Cancelamento (mover, dano, silêncio, morte,
  alvo convertido, saída de alcance, fim da partida) zera alvo/ticks
  **sem** devolver a metade já debitada.
- **FR-094-3 — Efeito**: no completion, debita a segunda metade, soma 1
  ao `enfraquecimento` do Nó (máx. 3; a 4ª aplicação não passa) e emite
  `plano_mestre:<peer>:<id>`. **Adaptações declaradas**: o "layout
  defensivo revelado" do GDD não tem equivalente (o protótipo não tem
  névoa de guerra; o estado observável é o enfraquecimento + sinal); o
  -10% por acúmulo aos "NPCs daquela ilha" vira redução global do dano de
  PNJ pelo maior acúmulo entre os Nós (sem associação PNJ↔ilha).
- **FR-094-4 — Cliente**: tecla `Digit5` agenda no Nó mais próximo (o
  `sim` recusa além de 25 m), após conferir nível ≥6, Fôlego ≥40,
  recarga e vida; 15º slot `5 Plano` com fração de recarga; fileira por
  `TOTAL_SLOTS_HUD` (compacto 48/4/792 → 617,8px físicos ≤ 640; normal
  76/8/1268); fonte compacta 11px; rótulo do feed `plano_mestre` →
  "Plano Mestre: defensores enfraquecidos".
- **FR-094-5 — Estado/hash/servidor**: `plano_recarga_ticks`,
  `plano_ticks`, `plano_no_alvo` do jogador e `enfraquecimento` do Nó
  entram no hash canônico; servidor headless sem diff em produção;
  contagens de contrato 27→28 e 21 com destino (28 − 7 exceções).

## Fora do escopo

Revelação de layout (sem névoa), associação PNJ↔ilha, sobreposição de
canalização com a Sabotagem no mesmo tick (cota por ação), uso pelos bots
locais, `Ouro`, demais habilidades da Fase 5.
