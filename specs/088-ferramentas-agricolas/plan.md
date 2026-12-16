# Plan — Camponês W: Ferramentas Agrícolas (088)

Assess enxuto com `Veredito: go` em
`.specify/assessments/ferramentas-agricolas/decision.md`; desenho
reverificado contra o código no ciclo 088 (moldes: Carga 087, Fuga
068, Resiliência 069, Greve 086).

1. **Sim — constantes/token**: `CUSTO_FERRAMENTAS_FOLEGO=10`,
   `RECARGA_FERRAMENTAS_TICKS=90`, `TICKS_LENTIDAO_ENXADA=60`,
   `ALCANCE_DELTA_M=15.0`, `FATOR_MOVIMENTO_FAMILIARIDADE=1.25`,
   `FATOR_LENTIDAO_FAMILIARIDADE=0.865`; token ao fim de
   `ACOES_PERMITIDAS`; nível 2 (slot W); **sem** bloqueio por
   silêncio (fora de `acao_bloqueada_por_silencio`);
   `CodigoRecusa::FerramentasEmRecarga`; quinta exceção de
   `acao_exige_destino` (pessoal, molde Fuga) com doc atualizada
   (ações com destino permanecem 18).
2. **Sim — estado**: enum `PosturaAgricola { Enxada, Familiaridade }`;
   `Jogador.postura: Option<PosturaAgricola>` +
   `ferramentas_recarga_ticks` (literais `None`/`0`); decay da
   recarga em `avancar_ferramentas_agricolas` (chamada após
   `avancar_carga_piquete` em `avancar_tick`); `Pnj.lentidao_ticks`
   (literal 0 nos seeds) com decay junto aos demais contadores de
   PNJ; hash: campos novos ao fim dos registros de jogador e de PNJ.
3. **Sim — aplicação**: `aplicar_ferramentas_agricolas` (molde Fuga
   sem destino: Fôlego ≥10, recarga zerada → cota 1/tick `BTreeSet`
   → debita, recarga=90, alterna postura, sinal
   `ferramentas_agricolas:<peer>:<postura>`); despacho em
   `fase_skills`; `validar_ferramentas_agricolas` Fôlego→recarga por
   `ValidacaoComandos` (sem checagem de destino).
4. **Sim — Enxada**: gancho em `aplicar_ataque` (após o dano, se a
   postura do atacante for Enxada: `lentidao_ticks=60` atribuído à
   vítima) e em `aplicar_ataque_pnj` (após `aplicar_dano_a_pnj`:
   `lentidao_ticks=60` ao PNJ); cadência lenta em `fase_ataque_pnjs`:
   `ataque_ticks` só avança quando `(tick + id) % 5 != 4` (≈4/5),
   mantidos os ramos confuso/inoperante.
5. **Sim — Familiaridade/Delta**: helper
   `dentro_do_delta(mundo, pos)` = algum `PontoDeColeta` a ≤15 m
   (molde Resiliência/`dentro_do_alcance`); no ramo `mover` da
   validação, com postura Familiaridade no Delta: limite ×1,25 e,
   sob lentidão, fator 0,865 em vez de 0,85.
6. **Cliente**: tecla `O` (única letra livre no mapa atual; `C` é a
   coleta) agenda o token sem
   destino via sistema dedicado no molde das `solicitar_*`
   (conferências no espelho: nível ≥2, Fôlego ≥10, recarga zerada);
   helper puro `rotulo_postura` na lib (+ testes) para o nome do
   slot ("Ferram."→postura corrente) e rótulo do feed
   `ferramentas_agricolas:<peer>:<postura>` na lib (+ teste);
   `SLOTS_ACAO` 9→10 e `LARGURA_SLOTS_LAYOUT_PX` recalculada para
   10 slots com âncoras dos testes da lib revisadas por execução.
7. **Testes**: integração no `sim` (alternância/recusas/nível,
   Enxada em jogador e PNJ com cadência 4/5, Familiaridade dentro/
   fora do Delta, resistência 0,865, hash por campo, determinismo),
   lib (rótulos/largura), contagem/goldens do servidor atualizados
   por execução (23 ações, 18 com destino).
