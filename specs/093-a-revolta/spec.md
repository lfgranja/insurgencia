# Spec — Camponês R: A Revolta (093)

- **Feature**: 093-a-revolta
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.5 Camponês R, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `76da230` (092 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`.

## Requisitos

- **FR-093-1 — Ação e contrato**: token `a_revolta` em `ACOES_PERMITIDAS`
  (26→27), ação pessoal **sem destino** (7ª exceção de
  `acao_exige_destino`); custo 45 de Fôlego + 20 Suprimentos (débito
  imediato), recarga de 3300 ticks (110 s), nível mínimo 6, bloqueada por
  silêncio, 1 aplicação/conjurador/tick. Recusas tipadas: `RevoltaEmRecarga`
  (nova), `FolegoInsuficiente`, `SaldoInsuficiente`.
- **FR-093-2 — Paramilitares** (força paramilitar, guarda civil, grupo armado, exército irregular): ao conjurar, invoca 3 `Paramilitar` (id
  monotônico `proximo_paramilitar_id`) em offsets fixos de 2 m ao redor do
  conjurador, `pv = 200`, `equipe` do dono, `ticks_restantes = 360`
  (12 s); expiram ao zerar. Sinal `a_revolta:<peer>:3`.
- **FR-093-3 — Defesa**: `avancar_paramilitares` (no tick) acumula
  `ataque_ticks`; na cadência `TICKS_ATAQUE_PNJ` ataca o jogador de
  equipe diferente mais próximo a até 2 m (`DANO_ATAQUE_PNJ` pela rota
  única). Aliados nunca são alvo. **Adaptações declaradas**: paramilitares
  estáticos (sem seguir; o protótipo não move PNJs) e não são alvo de
  ataque neste ciclo.
- **FR-093-4 — Cliente**: tecla `Digit4` sem destino (espelho confere
  nível ≥6, Fôlego ≥45, Suprimentos ≥20 e recarga); 14º slot `4 Revolta`
  com fração de recarga; fileira recalibrada para 14 slots (compacto
  52/4/796 layout → 620,9px físicos ≤ 640; normal 76/8/1184), fonte
  compacta 12px; rótulo do feed `a_revolta` → "A Revolta: paramilitares
  convocados".
- **FR-093-5 — Estado/hash/servidor**: `revolta_recarga_ticks` no jogador
  e `paramilitares` no hash canônico; servidor headless sem diff em produção;
  contagens de contrato 26→27 e 20 com destino (27 − 7 exceções).

## Fora do escopo

Seguir/deslocar paramilitares, paramilitares como alvo, velocidade de
ataque, itens/Ouro, uso pelos bots locais, `Ouro`, demais habilidades da
Fase 5. **Adaptações declaradas (ACR 093)**: os paramilitares **não**
contam como Súditos para Discurso Inspirador/Propaganda (critério do GDD
§10.5 não implementado: não entram em `suditos`); execução **instantânea**
no tick do comando (sem o 1 s do GDD, molde dos demais ciclos); com a
convenção de expiração-antes-da-ação, o paramilitar atua por 359 ticks
(último ataque no tick 270), como armadilhas e linhas de defesa.
