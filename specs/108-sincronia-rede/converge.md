# Converge: 108-sincronia-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ServidorRede::sincronias_iniciadas()`.
- T002/T003: `sincronia_exige_peers_distintos` e `um_unico_peer_nao_inicia_sincronia`.
- T004: `cargo nextest run -p insurgencia-servidor --test rede` → 18 testes, 18 passaram, 0 pulados.
- T005: `./verify.sh` → `ALL STAGES OK`, 398/398 testes.
- Desvio: nenhum. FR-108-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 221) e correções

- Médio: o teste de peer único agora envia 3 sinalizações (ticks 5/15/25) — falharia se o conjunto de sinalizadores virasse contador cego.
- Baixos: tasks T006–T008 marcadas; Status da spec atualizado.
- Nits: mídia sem U+2192 (ASCII `->`); doc do accessor sem escopo indevido à Ilha Meio.
