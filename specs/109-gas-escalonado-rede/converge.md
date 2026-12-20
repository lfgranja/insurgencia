# Converge: 109-gas-escalonado-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ServidorRede::vida(peer_id)`.
- T002: `entrada_pingada_aplica_gas_na_rede` (320 ticks).
- T003: `cargo nextest run -p insurgencia-servidor --test rede` → 19 testes, 19 passaram, 0 pulados.
- T004: `./verify.sh` → `ALL STAGES OK`, 399/399 testes.
- Desvio: nenhum. FR-109-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 224) e correções

- Nits: comentário do orçamento de ticks corrigido; ids dos peers vêm do resultado e `vida > 0` asserido; Status da spec e tasks atualizados.
- Baixo (timing): a folga de ~3,5 s é do desenho; atraso maior fica vermelho, nunca verde falso.
