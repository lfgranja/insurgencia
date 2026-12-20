# Converge: 106-roteiro-cliente-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001/T002/T003: `PassoRoteiro`, consumo no `passo_cliente` (mover padrão só com roteiro vazio) e `ClienteRede::novo_com_roteiro`.
- T004: `coleta_legitima_por_roteiro_credita_materiais` (210 ticks).
- T005: `cargo nextest run -p insurgencia-servidor --test rede` → 15 testes, 15 passaram, 0 pulados.
- T006: `./verify.sh` → `ALL STAGES OK`, 395/395 testes (após corrigir 2 lints `cast_possible_wrap` do teste).
- Desvio: 1 falha de lint no primeiro gate, corrigida no ciclo (sem casts). FR-106-001..005 cobertos.
