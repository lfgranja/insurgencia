# Converge: 123-dois-jogadores

Append-only.

## 2026-12-21 — implementação

- T001: `dois_jogadores_agem_na_rede` em `crates/servidor/tests/rede.rs` (test-only; nenhum código de produção muda).
- T002: `./verify.sh` → `ALL STAGES OK`, 413/413 testes (2 lentos).
- Desvio: nenhum. FR-123-001..004 cobertos.

## 2026-12-21 — ACR rodada 1 (PR 260) e correções

- Baixo: a alegação "mesmo tick" foi rebaixada na spec e na mídia (cada cliente envia no seu tick 5 do espelho; a não interferência não depende do tick exato).
- Nit: docstring do renderer corrigida.
