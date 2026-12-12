# Plan — Patrulha dos bots locais (080)

Assess enxuto com `go` em `.specify/assessments/patrulha-bots/decision.md`;
desenho reverificado contra o código no ciclo 080.

1. **Lib**: ramo `peer_id >= 7` no início do laço de `comandos_bots` (após o
   lookup, antes dos gates de líder): só os 4 slots de idle têm patrulha
   (índice inválido ⇒ pula); helper puro
   `destino_patrulha(posicao, tick, peer) -> (f64,f64)` — passo clampado de
   0,9m rumo ao canto corrente de `(±120,±90)m` (ciclo
   `(tick/300 + peer) mod 4`; o perímetro de ±1m da 1ª versão colidia no
   centro do minimapa, indistinguível). Guardas de imobilizado/enfileirado
   e pré-validação de `mover` como nos líderes.
2. **Minimapa (main.rs)**: ids 7–10 no spawn de marcadores (cores próprias)
   + braço `7..=10` na sincronização via `pos_jogadores(ponto.0)`; ausente
   ⇒ `Visibility::Hidden` pelo caminho existente. Nenhum `ModoBots` novo.
3. **Testes**: unidade (passo/guarda/lote) + harness de 20 ticks contido no
   quadrado; `bots_vencem_*` do 077 deve seguir verde (hash novo, ainda
   determinístico entre runs).
4. **Prova**: captura headless `--bots` 1280×720 em frame avançado (180)
   mostrando marcadores deslocados; captura sem flag como regressão.
5. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 080.
