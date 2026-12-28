# Checklist de Qualidade — Feature 145: Escambo e Monopólio com tecla e HUD no cliente

- [ ] Tecla `6` agenda `escambo_materiais` com destino no ponto de coleta mais próximo (≤3 m).
- [ ] Tecla `7` agenda `escambo_suprimentos` com destino no ponto de coleta mais próximo (≤3 m).
- [ ] Tecla `8` agenda `monopolio_local` com destino no ponto de coleta mais próximo (≤10 m), nível ≥ 3.
- [ ] Recusa por falta de Fôlego/Ouro/recarga/nível não agenda comando e não avança `seq`/`request_id`.
- [ ] Recusa por fora de alcance não agenda comando.
- [ ] `acao_exige_destino` respeitado: servidor exige `[x y]` para as 3 ações (não entram na exception list).
- [ ] Testes de lib do cliente passam (`cargo nextest run -p insurgencia-cliente --lib`).
- [ ] `./verify.sh` → `ALL STAGES OK`.
- [ ] 6 gates Python PASS.
