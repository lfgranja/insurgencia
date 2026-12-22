# Implementation Plan (134)

- `crates/modulo-cli/src/lib.rs`: `ValidacaoModulo` + `validar` (leitura pura) e `ErroModulo::Invalido`.
- `crates/modulo-cli/src/main.rs`: subcomando `validar <DIR> [--json]` com ExitCode 0/1/2.
- `crates/modulo-cli/tests/editor.rs`: testes de lib e de CLI via `CARGO_BIN_EXE_insurgencia-modulo`.
- Sem escrita, sem dependência nova.
