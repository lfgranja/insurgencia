# Converge: 114-rede-crate

Append-only.

## 2026-12-20 — implementação

- T001/T002: `crates/rede` (`insurgencia-rede`) com `protocolo` movido por `git mv`; `servidor` depende e reexporta (`pub use insurgencia_rede::protocolo;`).
- T003: `Cargo.lock` atualizado; `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51 testes, 51 passaram.
- T004: `./verify.sh` → `ALL STAGES OK`, 403/403 testes (1 lento).
- Desvio: nenhum. FR-114-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 238) e correções

- Baixo: dependências órfãs (`serde`, `serde_json`, `sha2`) removidas do `servidor`; `Cargo.lock` atualizado; `test-roadmap.md` criado; T006/T007 marcadas.
- Nits: Status da spec; SemVer/changelog e nota de R6 não executável no release.
- Após as remoções: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 51/51; `./verify.sh` → `ALL STAGES OK`, 403/403.
