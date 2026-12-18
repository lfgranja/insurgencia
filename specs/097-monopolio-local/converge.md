# Converge — 097 Monopólio Local

- Ação `monopolio_local` no registro (**31**), nível 3 (slot E), bloqueada por silêncio, destino obrigatório.
- Estado: `PontoDeColeta.monopolio_ticks`/`monopolio_dono`; `Jogador.monopolio_recarga_ticks`; recusas `MonopolioEmRecarga`/`MonopolioAtivo`.
- Efeito: 30 Ouro + 30 Fôlego; recarga de 540 ticks; 240 ticks de monopólio com +5 Ouro ao time a cada 30 ticks; coleta restrita ao dono (início e manutenção do ciclo).
- Hash: campos do ponto e recarga do jogador cobertos (teste de sensibilidade dedicado).
- Acabamento: contagens de tripwire em `sim`/`servidor` atualizadas (31 ações; 24 com destino).
- Adaptação declarada: o protótipo não modela funções/classes por jogador — "Aliança" = conjurador do monopólio.
- Servidor: sem mudança de código de produção; testes de whitelist fixam a contagem.
- Cliente: sem tecla/HUD neste ciclo (declarado no PR).
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
