# Validate (R4) — patrulha-bots

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-080-1..4)

- FR-080-1: ramo estrito `peer>=7` em `comandos_bots` emite no máximo um
  `mover` por chamada rumo ao canto corrente do ciclo (±120,±90m por
  tick), passo clampado de 0,9m pré-validado, com guardas de imobilizado
  e enfileirado `[EV]`.
- FR-080-2: marcadores 7–10 spawnados no minimapa com cores próprias e
  sincronizados por `pos_jogadores`; ausentes ⇒ ocultos `[EV]` (capturas).
- FR-080-3: harness mantém os bots dentro dos limites dos cantos por 20
  ticks com posição mudando; vitória do 077 intacta com hash
  reproduzível entre execuções `[EV]`.
- FR-080-4: diff só em `crates/cliente` (+docs); sem a flag, captura
  byte-idêntica à do 075 `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Bots 7–10 não têm avatar 3D nem molduras — existência visível = marcador
   no minimapa (+ rótulo `(espelho, sem rede)` do 077 na HUD).
2. A GUI decide 1×/frame e avança 0–4 ticks/frame: deslocamento visível
   na captura é ilustrativo; o oráculo é o harness tick-a-tick da lib.
3. O hash da partida com patrulha difere do ciclo 077 (comandos novos de
   `mover`) — determinístico entre execuções, sem golden externo.
4. Custo ms/frame `[NV]` (policy ≤7 decisões/frame). R6 não executável (BF-007).
