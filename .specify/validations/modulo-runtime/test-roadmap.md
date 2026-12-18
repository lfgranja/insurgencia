# Test roadmap — modulo-runtime (095)

Escopo: FR-095-1..4 / T002–T007 (`specs/095-modulo-runtime/`).
Pré-condições: worktree própria em `origin/dev` (2078c60); sem display.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-contratos` | 10 testes: 7 anteriores + 3 novos (módulo válido; formato/campos; versão/hash/regras) | sim |
| 2 | `cargo test -p insurgencia-sim` | suíte completa + 2 novos (carga Ok; leitura e hash divergente com código estável) | sim |
| 3 | `cargo test -p insurgencia-servidor` | 22 testes: 20 anteriores + 2 novos (`--modulo modulos/exemplo`; diretório inválido e forma errada) | sim |
| 4 | `./verify.sh` | check → clippy `-D warnings` → nextest → fmt; `ALL STAGES OK` | sim |
| 5 | 5 gates Python (`scripts/ci/`) | `spec_dirs=90 gaps=0` (baseline +1), DAG/IDs/hub-docs PASS | sim |
| 6 | Inspeção visual | **N/A** — sem mudança de UI no cliente (núcleo/CLI); declaração obrigatória no PR | N/A |
| 7 | ACR independente | achados no PR; blocker determinístico ⇒ corrigir (teto 2 rodadas) | não |
| 8 | CI remoto no head exato + recheck pré-merge | `gates` + `rust` success no head | sim |

Rollback: pré-merge, abandonar a branch; pós-merge, `git revert` do merge em
`dev` (CLI volta a `--ticks N` apenas; sem migração de dados).
