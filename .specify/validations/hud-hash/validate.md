# Validação R4 — hud-hash

**Data:** 2026-12-08
**Roteiro:** `test-roadmap.md`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-cliente --lib` | ver `evidence.md` | PASS |
| 2 | `cargo check -p insurgencia-cliente --all-targets` | ver `evidence.md` | PASS |
| 3 | `./verify.sh` | ver `evidence.md` | PASS |

Aprovação R4: **aprovado** — todos os passos automatizáveis PASS; a observação
visual da HUD foi dispensada (ambiente sem display), registrada em `evidence.md`.
