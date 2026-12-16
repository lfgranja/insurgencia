# Test roadmap — estado-pos-087 (docs-only)

Escopo: consolidação documental pós-ciclo-087 (`AGENTS.md`, `ROADMAP.md`, `OBJETIVO.md`).
Sem mudança de comportamento de código; sem superfície de usuário (`N/A — sem superfície de usuário`).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_sdd_completeness.py` e os demais 4 gates de CI (`check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `hub_docs_gate.py`) na worktree | 5/5 PASS, exit 0 | sim |
| 2 | `./verify.sh` na worktree (alvo: `ALL STAGES OK`) | check → clippy `-D warnings` → nextest (fallback `cargo test`) → fmt `--check`, exit 0 | sim |
| 3 | Revisão factual do diff contra `origin/dev`: contagens (linhas/tokens/specs), SHAs, ancestralidade `main`/`dev`, claims de CI — recomputar do repo, não confiar na prosa | sem divergência; divergência ⇒ corrigir a nota, nunca o fato | parcial (comandos) |
| 4 | ACR independente (agente de contexto limpo, sem a autoavaliação do autor) | achados registrados; blocker determinístico ⇒ corrigir e re-revisar (teto 2 rounds) | não |
| 5 | CI remoto no head exato do PR (jobs `gates`+`rust`) observado ao vivo via `gh` + recheck pré-merge | `success` no head SHA do PR | sim |

Rollback: pré-merge, abandonar a branch `docs/estado-pos-087`; pós-merge, `git revert` do commit de merge em `dev` (sem force-push).
