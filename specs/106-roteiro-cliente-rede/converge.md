# Converge: 106-roteiro-cliente-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001/T002/T003: `PassoRoteiro`, consumo no `passo_cliente` (mover padrão só com roteiro vazio) e `ClienteRede::novo_com_roteiro`.
- T004: `coleta_legitima_por_roteiro_credita_materiais` (210 ticks).
- T005: `cargo nextest run -p insurgencia-servidor --test rede` → 15 testes, 15 passaram, 0 pulados.
- T006: `./verify.sh` → `ALL STAGES OK`, 395/395 testes (após corrigir 2 lints `cast_possible_wrap` do teste).
- Desvio: 1 falha de lint no primeiro gate, corrigida no ciclo (sem casts). FR-106-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 216) e correções

- Baixo: `materiais >= 10` (dois ciclos) e `posicao_final == (-4, 4)`, provando crédito sustentado e que os waypoints foram aceitos um a um; `outro.id != 0`; `debug_assert` de roteiro ordenado; tasks T007/T008 marcadas.
- Timing: coleta ~tick 80, ciclos em 90 ticks, partida de 330 → folga declarada.
