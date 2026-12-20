# Converge: 114-rede-crate

Append-only.

## 2026-12-20 — implementação

- T001/T002: `crates/rede` (`insurgencia-rede`) com `protocolo` movido por `git mv`; `servidor` depende e reexporta (`pub use insurgencia_rede::protocolo;`).
- T003: `Cargo.lock` atualizado; `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51 testes, 51 passaram.
- T004: `./verify.sh` → `ALL STAGES OK`, 403/403 testes (1 lento).
- Desvio: nenhum. FR-114-001..005 cobertos.
