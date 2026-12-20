# Converge: 107-captura-topo-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `captura_legitima_da_ilha_topo_pela_rede` em `crates/servidor/tests/rede.rs` (test-only; nenhum arquivo de produção muda).
- T002: `cargo nextest run -p insurgencia-servidor --test rede` → 16 testes, 16 passaram, 0 pulados.
- T003: `./verify.sh` → `ALL STAGES OK`, 396/396 testes.
- Desvio: nenhum. FR-107-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 219) e correções

- Baixos: tasks T004–T006 marcadas; Status da spec atualizado.
- Nits: distância da spec corrigida (0,36 m da alvo; 1,58 m da não-alvo mais próxima); docstring do renderer; alegação de separação das alavancas corrigida no research (L1–L2 = 1,729 m < 2,0 m; inequivocidade pelos pontos escolhidos).
