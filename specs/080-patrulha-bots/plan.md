# Plan — Patrulha dos bots locais (080)

Assess enxuto com `go` em `.specify/assessments/patrulha-bots/decision.md`;
desenho reverificado contra o código no ciclo 080.

1. **Lib**: ramo `peer_id >= 7` no início do laço de `comandos_bots` (após o
   lookup, antes dos gates de líder): idle =
   `POSICOES_BOTS_IDLE[peer−7]` (índice inválido ⇒ pula); helper puro
   `destino_patrulha(posicao, idle) -> Option<(f64,f64)>` sobre o ciclo de
   8 offsets — posição atual fora do ciclo ⇒ `None`. Guardas de
   imobilizado/enfileirado e pré-validação de `mover` como nos líderes.
2. **Minimapa (main.rs)**: ids 7–10 no spawn de marcadores (cores próprias)
   + braço `7..=10` na sincronização via `pos_jogadores(ponto.0)`; ausente
   ⇒ `Visibility::Hidden` pelo caminho existente. Nenhum `ModoBots` novo.
3. **Testes**: unidade (passo/guarda/lote) + harness de 20 ticks contido no
   quadrado; `bots_vencem_*` do 077 deve seguir verde (hash novo, ainda
   determinístico entre runs).
4. **Prova**: captura headless `--bots` 1280×720 em frame avançado (240)
   mostrando marcadores deslocados; captura sem flag como regressão.
5. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 080.
