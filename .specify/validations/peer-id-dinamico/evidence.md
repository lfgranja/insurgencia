# Evidence — peer-id-dinamico (141)

**Data**: 2026-12-24 · **Worktree**: `.specify/queue/worktrees/ciclo-141-peer-id` (base `origin/dev=5346cca`) · **Branch**: `feature/141-peer-id-dinamico`

## Comandos e saídas observados

- `cargo check --locked -p insurgencia-cliente --all-targets` → `Finished dev profile ... in 7.59s` (após ajustes: 2 erros de `escala_prop`/`solicitar_sincronia` corrigidos).
- `cargo clippy --locked -p insurgencia-cliente -p insurgencia-rede --all-targets -- -D warnings` → `Finished` sem avisos (com `#[expect(clippy::too_many_arguments)]` em `configurar`/`atualizar_texto`).
- `./verify.sh` → `ALL STAGES OK`; stage 3 `cargo nextest run --workspace`: **441 tests run: 441 passed, 1 skipped** (inclui `peer_local_default_e_um` e `espectador_compartilhado_espelha_em_thread` com `id() == 1`).
- Gates Python (6/6): `sdd-completeness PASS (spec_dirs=134 gaps=0)`, `work-order-dag PASS (files=134 tasks=1183 edges=341 cycles=0)`, `task-id-uniqueness PASS (tasks_files=134 duplicates=0)`, `converge-append-only PASS (files=113 baselined=113)`, `hub-docs-gate PASS (0 errors, 0 warnings)`, `check_asset_manifest PASS (entradas=267 erros=0)`.
- `grep -n 'PEER_ID' crates/cliente/src/main.rs` → apenas `PEER_ID_PADRAO` (constante de default solo).
- Correções ACR r1: `cargo test --locked -p insurgencia-cliente --bin insurgencia-cliente` → **6 passed** (`peer_local_default_e_um`, `sincronia_conectada_usa_o_peer_do_link_e_solo_rotaciona`, `presenca_conectada_conta_peers_2_e_3_e_solo_exclui_scaffolds`, `rotulo_da_moldura_marca_voce_no_peer_local`, `servidor_aceita_as_duas_formas`, `servidor_recusa_formas_invalidas`); `cargo clippy -p insurgencia-cliente -p insurgencia-rede --all-targets -- -D warnings` limpo.
- `git diff --stat` do commit da feature: `crates/rede/src/{rede,espectador}.rs`, `crates/cliente/src/main.rs`, `crates/servidor/tests/rede.rs`, artefatos SDD e mídia.

## Pendências [NV]

- LAN física entre 2 máquinas reais e 2 janelas humanas simultâneas; resize/HiDPI em GUI real; profiling de frame.
- CI remoto no head do PR (`[NV]` até observação no PR; atualizado no relatório do ciclo).
