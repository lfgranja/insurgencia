# Converge: 115-conexao-crate

Append-only.

## 2026-12-20 — implementação

- T001/T002: `rede.rs` movido para `insurgencia-rede`; `servidor` reexporta `{protocolo, rede}` e ficou com `sim` + `rede`.
- T003: `Cargo.lock` atualizado; `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51 testes, 51 passaram.
- T004: `./verify.sh` → `ALL STAGES OK`, 403/403 testes (1 lento).
- Desvio: nenhum. FR-115-001..005 cobertos.
