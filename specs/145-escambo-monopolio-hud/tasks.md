# Tarefas — Feature 145: Escambo e Monopólio com tecla e HUD no cliente

T1. Helper `posicao_ponto_coleta_mais_proximo(mundo, jogador)` no cliente (distância ao quadrado + `total_cmp`, desempate por menor id).
T2. Handler `solicitar_escambo_materiais` (tecla `Digit6`): valida nível ≥ 1, Fôlego ≥ 10, Ouro ≥ 20, escambo_recarga_ticks == 0, ponto de coleta a ≤ 3 m; agenda comando com destino.
T3. Handler `solicitar_escambo_suprimentos` (tecla `Digit7`): idêntico ao T2, ação `escambo_suprimentos`.
T4. Handler `solicitar_monopolio_local` (tecla `Digit8`): valida nível ≥ 3, Fôlego ≥ 30, Ouro ≥ 30, monopolio_recarga_ticks == 0, ponto livre a ≤ 10 m; agenda comando com destino.
T5. Registrar T2/T3/T4 em `add_systems(Update, …)` ao lado dos demais sistemas de solicitação.
T6. Testes de lib do cliente: cada tecla agenda o comando correto com destino no ponto de coleta; recusa (fora de alcance, sem recurso, nível baixo, recarga) não avança monotônicos.
T7. `./verify.sh` ALL STAGES OK.
T8. 6 gates Python PASS.
