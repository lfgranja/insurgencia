# Converge — 099 Rotas Comerciais

- Ação `rotas_comerciais` no registro (**32**), nível 2 (slot W), bloqueada por silêncio, destino obrigatório.
- Estado: `Mundo.rotas`/`proxima_rota_id`; `Jogador.rota_ticks`/`rota_destino`/`rota_recarga_ticks`.
- Efeito: 35 Fôlego + recarga de 750 ticks no início; canalização de 60 ticks; rota de 600 ticks; +10 Ouro por travessia aliada (máx. 8).
- Cancelamento: dano ou `mover` cancelam a canalização sem devolver Fôlego.
- Hash: campos do jogador e coleção de rotas cobertos (teste de sensibilidade dedicado).
- Acabamento: contagens de tripwire em `sim`/`servidor` atualizadas (32 ações; 25 com destino).
- Adaptação declarada: sem mapa posicional de ilhas, a rota é o segmento posição do conjurador → destino (≤12 m).
- Servidor: sem mudança de código de produção; testes de whitelist fixam a contagem.
- Cliente: sem tecla/HUD neste ciclo (declarado no PR).
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- ACR (rodada 1): APPROVE sem crítico/alto; médios corrigidos com teste de silêncio/partida encerrada e sensibilidade do hash por campo; bordas cobertas (59/60 ticks, 12 m exato, duas direções, 7→8 travessias, dreno da recarga, vida completa da rota).
