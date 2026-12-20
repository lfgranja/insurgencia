# Converge: 104-mundo-semeado-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001/T002: `ServidorRede::semear` e `ClienteRede::semear` (via `sim::semear_espelho_local`); `ServidorRede::progresso_alavancas`.
- T003: teste `mundo_semeado_captura_forjada_nao_avanca`.
- T004: `cargo nextest run -p insurgencia-servidor --test rede` → 13 testes, 13 passaram, 0 pulados.
- T005: `./verify.sh` → `ALL STAGES OK`, 393/393 testes.
- Desvio: nenhum. FR-104-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 212) e correções

- Achado médio: o teste não provava que a tentativa forjada foi processada. Correção: `forjados_replicados == 1` e `comandos_aplicados > 0` (se fosse recusada na fronteira, o teste fica vermelho).
- Achado médio: T005–T008 marcadas.
- Achado baixo: `debug_assert_eq!(tick, 0)` nas duas `semear()`; comentário obsoleto do cenário vazio atualizado.
- Nit: R-1 do `analyze.md` reescrita (a semeadura ocorre antes do primeiro update que processa conexões; nenhum tick ocorreu).
