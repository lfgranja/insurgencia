# Evidência — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · **Worktree**: `.specify/queue/worktrees/cycle-063`.

## Por que não há captura de tela

O ALVO tem cliente Bevy, mas a superfície desta mudança (regra da simulação e validação) não é
observável sem display. O roteiro roda em CLI/Cargo, que é a superfície determinística autoritativa
do projeto (`./verify.sh` + gates Python). Justificativa registrada conforme 0.3: **sem display
disponível para captura autônoma**; nenhuma captura foi fabricada.

## Resultados

| # | Comando | Saída observada | Resultado |
|---:|---|---|---|
| 1 | `cargo test --locked -p insurgencia-sim --test simulacao` | `test result: ok. 127 passed; 0 failed` | PASS |
| 2 | `cargo test --locked -p insurgencia-servidor` | ver `/tmp/cycle063-tests.log` (execução consolidada da workspace) | a confirmar no fechamento |
| 3 | `cargo test --locked -p insurgencia-cliente --lib` | ver `/tmp/cycle063-tests.log` | a confirmar no fechamento |
| 4 | `cargo clippy ... -- -D warnings` | `Finished dev profile` sem warnings | PASS |
| 5 | `cargo fmt --all -- --check` | sem diferenças após aplicar `cargo fmt --all` | PASS |
| 6 | `cargo check --locked -p insurgencia-cliente --all-targets` | `Finished dev profile in 9.91s` | PASS |
| 7 | `check_sdd_completeness.py` | PASS após criar `validate/` e `release/` | PASS |
| 8 | `check_work_order_dag.py` | `PASS (files=62 tasks=662 edges=341 cycles=0)` (antes do `validate`) | PASS |
| 9 | `check_task_id_uniqueness.py` | `PASS (tasks_files=62 duplicates=0 baselined=0)` | PASS |
| 10 | `check_converge_append_only.py` | `PASS (files=43 baselined=43)` | PASS |
| 11 | `hub_docs_gate.py` | `PASS (0 errors, 0 warnings)` | PASS |
| 12 | Inspeção de código | `alavanca_mais_proxima`, `aplicar_sinalizar_alavanca`, `AlavancaForaDeAlcance`, `serializar_alavancas`, `solicitar_sinalizar_alavanca`, linha `Alavancas:` na HUD | PASS |
| 13 | `git grep -c '#[test]' -- '*.rs'` | 183 no total; 127 em `simulacao.rs` | PASS |

## Observações

- A compilação do cliente falhava em `cc-1.11.3` por extração corrompida no cache local do registry
  (arquivos `apple.rs`, `generated/`, `llvm.rs`, `parser/` ausentes). Reextração resolveu; `Cargo.lock`
  e `Cargo.toml` permaneceram intactos (`git status` limpo para ambos).
- `cargo test --locked --workspace` foi executado em background para consolidar os passos 2, 3 e 5;
  a saída completa fica em `/tmp/cycle063-tests.log` e é resumida no PR.

## Fechamento local — 2026-12-07

| # | Comando | Saída observada | Resultado |
|---:|---|---|---|
| 1 | `cargo test --locked -p insurgencia-sim --test simulacao` | `test result: ok. 127 passed; 0 failed` | PASS |
| 2 | `cargo test --locked -p insurgencia-servidor` | `6 passed` + `12 passed`, 0 falhas | PASS |
| 3 | `cargo test --locked --workspace` (background) | sim/cliente/contratos/metricas/exportacao verdes; primeira execução do servidor falhou em `todas_as_dezesseis_acoes_do_sim_sao_aceitas_pela_whitelist_do_cli` | corrigido e reexecutado |
| 4 | `cargo clippy ... -- -D warnings` | sem warnings | PASS |
| 5 | `cargo fmt --all -- --check` | `FMT_OK` | PASS |
| 6 | `cargo check --locked -p insurgencia-cliente --all-targets` | `Finished dev profile` | PASS |
| 7 | `check_sdd_completeness.py` | `PASS (spec_dirs=62 gaps=0 baselined=0 strict_from=88)` | PASS |
| 8 | `check_work_order_dag.py` | `PASS (files=62 tasks=662 edges=341 cycles=0)` | PASS |
| 9 | `check_task_id_uniqueness.py` | `PASS (tasks_files=62 duplicates=0 baselined=0)` | PASS |
| 10 | `check_converge_append_only.py` | `PASS (files=43 baselined=43)` | PASS |
| 11 | `hub_docs_gate.py` | `PASS (0 errors, 0 warnings)` | PASS |

### Correção registrada no fechamento

`todas_as_dezesseis_acoes_do_sim_sao_aceitas_pela_whitelist_do_cli` falhou porque a lista de recusas
tipadas do teste não incluía `AlavancaForaDeAlcance`. A asserção foi **ampliada com o novo código
tipado**, não enfraquecida: a intenção do teste (recusa sempre tipada, nunca erro de parser) foi
preservada, e a suíte do servidor voltou a passar (6 + 12).
