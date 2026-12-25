# Evidência de validação — sincronia-mvp (144)

**Data**: 2026-12-25 · **Worktree**: `.specify/queue/worktrees/ciclo-144` · **Base**: `origin/dev = fa9d10e` · **Branch**: `feature/144-sincronia-mvp`.

## Gate autoritativo

Comando: `CARGO_TARGET_DIR=/home/luis/.cache/cap144/target ./verify.sh` (worktree `ciclo-144`; cache de build reutilizado de capturas descartáveis; fontes do workspace tocadas para forçar recompilação real).

```text
verify.sh: stage 3 ok (285s)
     Summary [ 231.803s] 452 tests run: 452 passed (3 slow), 1 skipped
verify.sh: stage 4/4 — cargo fmt --all -- --check
verify.sh: stage 4 ok (1s)
verify.sh: ALL STAGES OK
```

- Fases 1/2 (check/clippy) e 4 concluíram sem erros; saída final `ALL STAGES OK` observada em 2026-12-25 (UTC).
- `452 passed, 1 skipped` (antes: 448 + 4 novos testes líquidos: +3 no `sim`, +1 na rede; 1 renomeado/reescrito).

## Testes direcionados

```text
PASS [2.746s]  insurgencia-servidor::rede dois_peers_distintos_iniciam_sincronia
PASS [2.813s]  insurgencia-servidor::rede terceiro_peer_nao_inicia_segunda_sincronia
PASS [11.773s] insurgencia-servidor::rede entrada_pingada_aplica_gas_na_rede
Summary [11.775s] 3 tests run: 3 passed, 30 skipped
```

Testes do sim (execução focada anterior ao gate): `cargo test --locked -p insurgencia-sim --test simulacao` → `291 passed`; incluem `dois_sinais_de_sincronia_iniciam_desafio`, `peer_repetido_nao_inicia_sincronia`, `segundo_sinal_espacado_dentro_da_janela_inicia`, `terceiro_peer_apos_inicio_nao_inicia_nova_sincronia`, `jogador_silenciado_nao_sinaliza_sincronia`.

## Gates Python (6/6 PASS, 2026-12-25)

```text
check_sdd_completeness: sdd-completeness: PASS (spec_dirs=137 gaps=0 baselined=0 strict_from=88)
check_work_order_dag: work-order-dag: PASS (files=137 tasks=1208 edges=341 cycles=0)
check_task_id_uniqueness: task-id-uniqueness: PASS (tasks_files=137 duplicates=0 baselined=0)
check_converge_append_only: converge-append-only: PASS (files=116 baselined=116)
hub_docs_gate: hub-docs-gate: PASS (0 errors, 0 warnings)
check_asset_manifest: check_asset_manifest: PASS (entradas=267 erros=0)
```

## Capturas antes/depois (venue headless descartável)

- `docs/evidencias/ciclo-144-sincronia-mvp/hud-antes.png` — 1400×900 RGB, sha256 `cf8a2113368587d76a9986495cf92fdba98021d0c5ac565754cee8204cdf5dad`: `SINCRONIA 3/3`, 3 pips, `Sincronia: concluida (3/3)`, P1/P2/P3.
- `docs/evidencias/ciclo-144-sincronia-mvp/hud-depois.png` — 1400×900 RGB, sha256 `4daaf30d7ca584367f6560e8cfdc741a049b5e78424a463d12dc3fe68d22dad7`: `SINCRONIA 2/2`, 2 pips, `Sincronia: concluida (2/2)`, P1/P2.
- Receita e limitações em `docs/evidencias/ciclo-144-sincronia-mvp/evidence.md`; cópias descartáveis fora do repo em `~/.cache/cap144` (Winit desligado, `DISPLAY`/`WAYLAND_DISPLAY` removidos, `RenderTarget::Image` 1400×900 + `Camera2d` + `IsDefaultUiCamera` + `Screenshot::image`).

## Mídia didática

`python3 docs/media/sincronia-mvp/render.py` → `ok`; 3 PNGs 1400×900 + `logo-mdmv.png` (identidade MDMV colorida, setas ASCII `->`).

## Pendências

- CI do ALVO no head exato do PR: `[NV]` até observação ao vivo.
- ACR independente: a executar após abertura do PR.
- LAN física em duas máquinas/duas janelas humanas: `[NV]` (fora do escopo).
