# Plan — Intelectual R: Plano Mestre (094)

Assess enxuto com `Veredito: go` em
`.specify/assessments/plano-mestre/decision.md`; desenho reverificado
contra o código no ciclo 094 (moldes: canalização da Sabotagem 089,
rota de dano, `NoControle`).

1. **Sim — constantes/token**: `CUSTO_PLANO_FOLEGO=40`,
   `ALCANCE_PLANO_M=25.0`, `TICKS_PLANO=90`,
   `RECARGA_PLANO_TICKS=2700`, `MAX_ENFRAQUECIMENTO_NO=3`,
   `REDUCAO_PNJ_POR_ENFRAQUECIMENTO=10`; token ao fim de
   `ACOES_PERMITIDAS`; nível 6; silêncio bloqueia;
   `CodigoRecusa::PlanoEmRecarga`; razões `#[expect]` 27→28 ações.
2. **Sim — estado**: `Jogador.plano_recarga_ticks`/`plano_ticks`/
   `plano_no_alvo`; `NoControle.enfraquecimento`; hash de jogador e de Nó.
3. **Sim — validação**: `validar_plano_mestre(mundo, jogador, destino)`
   → vida, destino no Nó, ≤25 m, Nó não convertido, Fôlego ≥40, recarga.
4. **Sim — aplicação**: `iniciar_plano` (cota 1/tick, metade do custo,
   recarga, alvo/ticks); `avancar_planos` (decay, cancelamentos,
   completion com a outra metade, `enfraquecimento` saturando em 3,
   sinal); cancelamento nos ganchos de `mover` e de dano.
5. **Sim — efeito em PNJ**: `dano_ataque_pnj_efetivo()` aplicado em
   `fase_ataque_pnjs` (ataque a PNJ confuso e a jogador).
6. **Cliente**: `solicitar_plano_mestre` (Digit5, Nó mais próximo),
   15º slot, `TOTAL_SLOTS_HUD` como fonte única de contagem para
   fileira/arrays/geometria/testes, fileira recalibrada, fonte 11px no
   compacto, rótulo do feed.
7. **Testes**: integração no `sim` (canalização com teto de 3, interrupção
   com meia-carga, redução de dano de PNJ, guardas/recarga, hash),
   contagens do servidor (28/21) e âncoras da lib com `TOTAL_SLOTS_HUD`.
