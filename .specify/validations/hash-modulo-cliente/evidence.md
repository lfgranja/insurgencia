# Evidência de validação — hash-modulo-cliente (143)

**Data**: 2026-12-24 · **Worktree**: `.specify/queue/worktrees/ciclo-143` · **Base**: `origin/dev = 9850e15` + mudanças da spec 143.
**Venue**: sessão interativa local (worktree dedicada, sem cargo concorrente no mesmo worktree).

## Gate autoritativo

Comando: `./verify.sh` (worktree `ciclo-143`, execução iniciada 20:06Z, concluída 20:15Z).

```text
verify.sh: stage 1/4 — cargo check
verify.sh: stage 1 ok (6s)
verify.sh: stage 2/4 — cargo clippy
verify.sh: stage 2 ok (313s)
verify.sh: stage 3/4 — cargo nextest run --workspace
        PASS [   0.124s] ( 55/448) insurgencia-cliente::bin/insurgencia-cliente testes::hash_modulo_aceita_as_duas_formas
        PASS [   3.512s] (136/448) insurgencia-servidor::rede espectador_com_hash_de_modulo_dirige_servidor_que_exige
     Summary [ 265.706s] 448 tests run: 448 passed (3 slow), 1 skipped
verify.sh: stage 3 ok (1922s)
verify.sh: stage 4/4 — cargo fmt --all -- --check
verify.sh: stage 4 ok (7s)
verify.sh: ALL STAGES OK
```

- `448 passed, 1 skipped` (antes: 446 passed, 1 skipped; +2 testes novos).
- `cargo fmt --all` aplicado antes do gate; `stage 4` valida `--check`.
- Ajuste durante o gate: `main()` passou a extrair `conectar_servidor(&mut App, Option<SocketAddr>, Option<String>) -> bool` para satisfazer `clippy::too_many_lines` (pedantic) sem mudar comportamento; o teste novo usa `let h = |s: &[&str]| ...`.

## Gates Python (6/6 PASS, 20:15Z)

```text
check_sdd_completeness: sdd-completeness: PASS (spec_dirs=136 gaps=0 baselined=0 strict_from=88)
check_work_order_dag: work-order-dag: PASS (files=136 tasks=1196 edges=341 cycles=0)
check_task_id_uniqueness: task-id-uniqueness: PASS (tasks_files=136 duplicates=0 baselined=0)
check_converge_append_only: converge-append-only: PASS (files=115 baselined=115)
hub_docs_gate: hub-docs-gate: PASS (0 errors, 0 warnings)
check_asset_manifest: check_asset_manifest: PASS (entradas=267 erros=0)
```

## Mídia

Comando: `python3 docs/media/hash-modulo-cliente/render.py` → `ok`.
Saídas: `01-visao-geral.png`, `02-arquitetura.png`, `03-fluxo.png` (1400×900, logo MDMV colorida, setas ASCII `->`), versionadas em `docs/media/hash-modulo-cliente/`.

## Pendências registradas

- CI remoto do ALVO no head exato do PR: `[NV]` até observação ao vivo.
- ACR independente: a executar após abertura do PR.
- LAN física em duas máquinas e duas janelas humanas: `[NV]` (fora do escopo).
