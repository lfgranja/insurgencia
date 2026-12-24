# Evidência de validação — hash-modulo-cliente (143)

**Data**: 2026-12-24 · **Worktree**: `.specify/queue/worktrees/ciclo-143` · **Base**: `origin/dev = 9850e15` + mudanças da spec 143.
**Venue**: sessão interativa local (worktree dedicada, sem cargo concorrente no mesmo worktree).

## Gate autoritativo

Comando: `./verify.sh` (worktree `ciclo-143`, concluído em 2026-12-24T20:15Z; tempos por estágio conforme o log abaixo: stage 2 `313s`, stage 3 `1922s` incluindo a compilação do perfil de teste em `27m 31s`; o `Summary` do nextest mede só a execução dos testes, `265.706s`).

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

## Reexecução após ACR independente (PR #325)

ACR independente em contexto limpo (2026-12-24): veredito **APPROVE** (advisory), 0 BLOCKER/MAJOR, 1 MINOR (tempos do `evidence.md` corrigidos acima) e 3 LOW advisory — o assert `--hash-modulo=--bots` foi adicionado (agora 8 asserções) e os dois demais (menção no roteiro operacional; variante sem fila) ficam como follow-up.

Comando: `./verify.sh` reexecutado em 2026-12-24T20:30Z no mesmo worktree, após o ajuste do teste:

```text
verify.sh: stage 1 ok (30s)
verify.sh: stage 2 ok (16s)
     Summary [ 352.866s] 448 tests run: 448 passed (3 slow), 1 skipped
verify.sh: stage 3 ok (460s)
verify.sh: stage 4 ok (34s)
verify.sh: ALL STAGES OK
```

## Pendências registradas

- CI remoto do ALVO no head exato do PR: `[NV]` até observação ao vivo.
- ACR independente: concluída (APPROVE advisory) no head `10d7ee7`; ajustes em commit seguinte.
- LAN física em duas máquinas e duas janelas humanas: `[NV]` (fora do escopo).
