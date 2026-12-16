# Plan — Guerreiro E: Carga de Piquete (087)

Assess enxuto com `go` em
`.specify/assessments/carga-piquete/decision.md`; desenho reverificado
contra o código no ciclo 087 (moldes: Greve 086, Escudo 055, `mover`).

1. **Sim — constantes/token**: `CUSTO_CARGA=25`, `ALCANCE_CARGA_M=6.0`,
   `RECARGA_CARGA_TICKS=360`, `TICKS_LENTIDAO=60`,
   `EMPURRAO_CARGA_M=2.0`, `LARGURA_CORREDOR_CARGA_M=1.5`,
   `FATOR_LENTIDAO_MOVIMENTO=0.85`; token ao fim de
   `ACOES_PERMITIDAS`; nível 3; silêncio bloqueia;
   `CodigoRecusa::CargaEmRecarga`; razões `#[expect]` 21→22 ações.
2. **Sim — estado**: `Jogador.carga_recarga_ticks`+`lentidao_ticks`
   (literais 0; decay em `avancar_carga_piquete`, chamada após
   `avancar_fuga_sombras` em `avancar_tick`); hash ao fim do registro
   do jogador.
3. **Sim — aplicação**: `aplicar_carga_piquete` (molde Greve:
   destino≤6 m e ≠origem, Fôlego, recarga, não-silenciado → cota
   1/tick → debita, recarga=360, conjurador ao destino, empurra
   jogadores a ≤1,5 m do segmento 2 m no vetor + lentidão 60, sinal
   `carga_piquete:<peer>`); despacho em `fase_skills` com
   `BTreeSet` de cotas; `validar_carga_piquete`
   destino→Fôlego→recarga por `ValidacaoComandos`.
4. **Sim — lentidão no `mover`**: no ramo `mover` da validação, limite
   efetivo = `LIMITE_MOVIMENTO_M × 0,85` quando
   `lentidao_ticks>0`; demais caminhos intactos.
5. **Cliente**: helper puro `destino_carga_piquete(pos, direcao)` na
   lib (+ testes); sistema `solicitar_carga_piquete` separado (molde
   Greve, sem entrar na cadeia de 20): `KeyX`, destino = posição +
   direção de movimento pressionada normalizada ×6 m, conferências no
   espelho; slot na fileira com fração de recarga; rótulo do feed na
   lib (+ teste).
6. **Testes**: integração no `sim` (5 casos FR-087-1..5/3), lib
   (destino/rótulo), contagens/goldens do servidor atualizados pelo
   hash novo.
