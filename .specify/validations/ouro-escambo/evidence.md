# Evidência — ouro-escambo

Head: `feature/096-ouro-escambo` sobre `2078c60` (origin/dev). Data: 2026-12-18.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p insurgencia-sim --locked` | suíte do `sim` verde (7 testes novos inclusos) | PASS |
| 2 | `cargo test -p insurgencia-servidor --locked` | 20 testes, 0 falhas | PASS |
| 3 | `./verify.sh` | `ALL STAGES OK`; nextest `312 tests run: 312 passed, 0 skipped` | PASS |
| 4 | `python3 scripts/ci/check_sdd_completeness.py` | `PASS (spec_dirs=90 gaps=0 baselined=0 strict_from=88)` | PASS |
| 5 | `hub_docs_gate.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `check_work_order_dag.py` | PASS (converge: 69 arquivos, 69 baselinados) | PASS |
| 6 | `hash_estado_cobre_o_ouro_do_time` | hashes diferentes só por `ouro` | PASS |

Sem UI nesta mudança (`N/A — sem superfície de usuário` no cliente; teclas/HUD
de Ouro ficam para o próximo ciclo de cliente).
