# Plan — Camponês R: A Revolta (093)

Assess enxuto com `Veredito: go` em
`.specify/assessments/a-revolta/decision.md`; desenho reverificado contra
o código no ciclo 093 (moldes: fase_ataque_pnjs, rota única de dano,
token+recarga+hash dos ciclos 087–092).

1. **Sim — constantes/token**: `CUSTO_REVOLTA_FOLEGO=45`,
   `CUSTO_REVOLTA_SUPRIMENTOS=20`, `RECARGA_REVOLTA_TICKS=3300`,
   `TICKS_PARAMILITAR=360`, `PARAMILITARES_POR_REVOLTA=3`, `PV_PARAMILITAR=200`,
   `OFFSET_PARAMILITAR_M=2.0`; token ao fim de `ACOES_PERMITIDAS`; nível 6;
   silêncio bloqueia; `CodigoRecusa::RevoltaEmRecarga`; razões `#[expect]`
   26→27 ações.
2. **Sim — estado**: `Paramilitar` + `paramilitares`/`proximo_paramilitar_id` no
   `Mundo`; `Jogador.revolta_recarga_ticks` (literal 0; decay em
   `avancar_paramilitares`); hash do jogador e dos paramilitares.
3. **Sim — validação**: `validar_a_revolta` Fôlego→Suprimentos→recarga;
   dispensa de destino na lista única.
4. **Sim — aplicação**: `aplicar_a_revolta` (cota 1/tick, débitos,
   recarga, 3 paramilitares em offsets fixos, sinal); despacho em
   `fase_skills`; `avancar_paramilitares` no tick (cadência, alvo inimigo,
   expiração), com coleta de ids antes da mutação (emprestos).
5. **Cliente**: `solicitar_a_revolta` (Digit4), 14º slot nos arrays do
   HUD e da fileira, fileira recalibrada (52/4/796; 76/8/1184), fonte
   compacta 12px, rótulo do feed.
6. **Testes**: integração no `sim` (invocação/expiração/custo/sinal;
   ataque a inimigo sem ferir aliado; guardas/recarga/nível/silêncio;
   hash), lib (rótulos e âncoras da fileira), contagens do servidor (27/20).
