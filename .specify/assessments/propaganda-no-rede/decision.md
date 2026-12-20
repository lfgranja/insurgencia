# Decision: propaganda no Nó pela rede (111)

- **Slug**: propaganda-no-rede
- **Decided**: 2026-12-20
- **Veredito**: defer
- **Trigger**: a rede transportar função/nível do jogador (ou um mundo de teste com jogador nível 3)
- **Precondition**: `propaganda_no` deixar de ser recusada com `AcaoBloqueada` ("acao bloqueada por nivel") no mundo da rede
- **Revisit stage**: specify

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | A conversão de Nó é a condição de vitória e não tem prova na rede. |
| Evidence strength | strong | Nível mínimo 3 lido em `nivel_minimo_para_acao`; recusa observada no teste; função/nível ausentes do snapshot. |
| Value vs. inaction | adequate | Continua valioso, mas a fatia não fecha sem infraestrutura. |
| Feasibility / appetite fit | weak | Exige ~2400 ticks (2 level-ups + 600 de canal) - faixa onde o espelho já ficou atrás - ou mudança de protocolo. |
| Strategic fit | strong | É o caminho do aceite do MVP. |
| Risk posture | adequate | Adiar preserva a honestidade do aceite; forçar produziria verde falso. |

## Evidência do bloqueio (2026-12-20)

- O teste `propaganda_canalizada_converte_no_na_rede` (spec 111, não mesclada) fracassou com `recusas: ["acao bloqueada por nivel"]` e `nos_estado: [(1,0,false),(2,0,false),(3,0,false)]`.
- `nivel_minimo_para_acao("propaganda_no") = 3`; o jogador começa no nível 1 e sobe a cada `TICKS_POR_NIVEL = 900`.
- `Snapshot` transporta hash + jogadores (posição, vida, fôlego, seq, request_id), não função/nível; atribuí-los só no servidor dessincronizaria o espelho.
- Partidas longas (≥ 1400 ticks) já falharam a completude do espelho no CI (spec 110).

## Matriz de disposições

| Item | Disposição | Justificativa |
|---|---|---|
| Esperar 2 level-ups + canalizar (2400 ticks) | DEFER | Faixa de ticks onde o espelho já falhou; reabrir com o lag corrigido. |
| Mudar o protocolo para carregar nível/função | DEFER | Mudança de contrato; exige ADR/autorização. |
| Accessor de Resistência/Nós (bancada) | REJECT now | Sem consumidor até a canalização ser possível. |
| Não fazer nada permanente | REJECT | Deixa a vitória inalcançável na rede. |

## Handoff

- Problema: a vitória (conversão de Nós) não é exercitável na rede hoje.
- Conceito: adiar até o transporte de função/nível ou até o lag do espelho ser resolvido.
- Dentro: nenhum código neste ciclo; só esta decisão.
- Sucesso: Nó convertido e Resistência 70 na rede (quando reaberto).
