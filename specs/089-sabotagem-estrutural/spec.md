# Spec — Artesão R: Sabotagem Estrutural (089)

- **Feature**: 089-sabotagem-estrutural
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.3 Artesão R, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `f62a854` (088 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`. `atacar_no` e a
  Propaganda no Nó mantêm seus fluxos (a canalização da Sabotagem usa
  campos próprios).

## Requisitos

- **FR-089-1 — Ação e contrato**: token `sabotagem_estrutural` em
  `ACOES_PERMITIDAS` (23→24), destino obrigatório no ponto de um Nó a
  ≤5 m do conjurador (`ALCANCE_SABOTAGEM_M`, **adaptação declarada**:
  contato a distância, sem colisão física); custo 45 de Fôlego (débito
  no início, molde barreira) + 30 Materiais (débito só no completion),
  recarga de 3000 ticks (100 s), nível mínimo 6, bloqueada por
  silêncio, 1 aplicação/conjurador/tick. Recusas tipadas:
  `SabotagemEmRecarga` (nova), `DestinoInvalido`, `FolegoInsuficiente`,
  `SaldoInsuficiente`.
- **FR-089-2 — Canalização**: iniciar fixa `sabotagem_no_alvo` e zera
  `sabotagem_ticks`; a cada tick, `avancar_sabotagens` (antes de
  `fase_skills`, molde das construções automáticas) incrementa em 1
  se o alvo existe, não está convertido, e o jogador está vivo, não
  silenciado e a ≤5 m. `TICKS_SABOTAGEM = 120` (4 s). Cancelamento
  (zera os dois campos, sem consumir Materiais): `mover`, dano
  recebido, silêncio, alvo convertido/inativo, morte, saída de alcance
  ou Materiais insuficientes no completion (nunca completa com débito
  parcial). Fôlego não é devolvido.
- **FR-089-3 — Efeito**: no completion, debita 30 Materiais e aplica ao
  Nó o dano da regra do §6.2 (mesmo cálculo piso/teto de `atacar_no`;
  **adaptação declarada**: os 600 nominais do GDD são limitados pelo
  teto de dano direto) e `inativo_ticks = TICKS_INOPERANCIA_SABOTAGEM + 1`
  (241; 8 s, com a unidade extra consumida por `fase_vitoria` no
  próprio tick, molde `atacar_no`). Sinal
  `sabotagem_estrutural:<peer>:<no_id>`. Bônus de +25% de alvo marcado
  **não implementado**: a Análise do protótipo marca apenas PNJ
  (adaptação declarada).
- **FR-089-4 — Cliente**: tecla `Digit1` (sem letras livres no mapa
  atual; `R` já é Propaganda no Nó) agenda com destino = Nó mais
  próximo a ≤5 m (helper puro da lib, molde `posicao_no_mais_proximo`),
  após conferir nível ≥6, Fôlego ≥45, Materiais ≥30 e recarga zerada no
  espelho; 11º slot `1 Sabot.` com fração de recarga (fileira 924px,
  âncoras dos testes recalculadas); rótulo do feed
  `sabotagem_estrutural` → "Sabotagem Estrutural: canalizando".
- **FR-089-5 — Estado/hash/servidor**: `sabotagem_recarga_ticks`,
  `sabotagem_ticks` e `sabotagem_no_alvo` entram no hash ao fim do
  registro do jogador; servidor headless sem diff em produção;
  contagem de contrato 23→24 nos testes do servidor (18 com destino
  permanece: o token novo exige destino).

## Fora do escopo

Bônus de marca em Nó, barra 3D de canalização, colisão física com a
estrutura, uso pelos bots locais, `Ouro`, demais habilidades da Fase 5.
