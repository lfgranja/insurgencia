# Plan — Penalidade de grupo ×2 da Ilha do Topo (081)

Assess enxuto com `go` em `.specify/assessments/penalidade-topo/decision.md`;
desenho reverificado contra o código no ciclo 081.

1. **Sim — estado**: `penalidade_ativa: bool` em `DesafioAlavanca`
   (inicializado `false` em `adicionar_alavanca`, serializado ao fim de
   `serializar_desafios_alavanca` — muda o hash de mundos com desafio,
   esperado e travado pelos testes novos). Constantes:
   `RAIO_PRESENCA_PENALIDADE_M = 4.0` `[HIPÓTESE]`, `IDS_PENALIDADE_GRUPO = [101,102,103,104]`.
2. **Sim — ativação**: reestruturar `avancar_desafios_alavanca` por ilha
   (ids coletados antes do laço): capturada com latch ⇒ desativa extras e
   libera o latch; senão decrementa contadores (comportamento atual) e,
   sem latch, conta vivos por equipe a ≤4m de uma alavanca do desafio —
   ≥2 na mesma equipe ⇒ insere os 4 extras (posições derivadas das
   alavancas da ordem + ponto médio), `penalidade_ativa = true`, sinal
   `penalidade_topo:<ilha>`. Ordem de fases do tick inalterada.
3. **Cliente**: braço `penalidade_topo` em `rotulo_evento_sinal` (+ teste).
   Nenhum spawn novo: a contagem do debug já itera `pnjs` ativos.
4. **Testes**: integração no `sim` (solo/grupo/equipe/latch/captura) nos
   moldes de `mundo_com_alavancas`; hash antes/depois da ativação difere.
5. **Prova**: captura headless com debug forçado na cópia descartável —
   com `--bots` os líderes já estão a ≤4m das alavancas: PNJs 8 depois ×
   4 antes; sem flag também 8 (local+dummy
   já são 2 aliados) — o resto da tela é idêntico ao 079/080.
6. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 081.
