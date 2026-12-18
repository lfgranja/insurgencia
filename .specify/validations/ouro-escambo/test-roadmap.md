# Test roadmap — ouro-escambo

Pré-condições: worktree `ciclo-096` em `feature/096-ouro-escambo` (base `2078c60`), Rust 1.99.1, `cargo nextest`.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim --locked` | suíte do `sim` verde (inclui os 7 testes novos) | sim |
| 2 | `cargo test -p insurgencia-servidor --locked` | CLI verde com 30 ações / 23 com destino | sim |
| 3 | `./verify.sh` | `ALL STAGES OK` com 312 testes | sim |
| 4 | `python3 scripts/ci/*.py` (5 gates) | 5/5 PASS com a spec 096 completa | sim |
| 5 | Mutação manual: mundo com Ouro=1 vs Ouro=0 | hashes diferentes (`hash_estado_cobre_o_ouro_do_time`) | sim |

Rollback: `git revert` do commit do ciclo; nenhum estado persistido.
