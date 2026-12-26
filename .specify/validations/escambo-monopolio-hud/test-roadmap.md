# Roteiro de Validação — Feature 145: Escambo e Monopólio com tecla e HUD no cliente

**Escopo**: teclas `6`/`7`/`8` no cliente Bevy agendam `escambo_materiais`/`escambo_suprimentos`/`monopolio_local`; validação no espelho local; testes de lib; `./verify.sh`; 6 gates Python.

## Pré-condições
- Worktree em `feature/099-escambo-monopolio-hud`, base `origin/dev` (3d12bd3).
- Código aplicado: `crates/cliente/src/main.rs` (3 handlers + 3 registros), `crates/cliente/src/lib.rs` (3 funções puras + 9 testes), `specs/145-escambo-monopolio-hud/` (SDD completo).
- Nenhum outro path da sessão tocado (checkout compartilhado mantém seus 39 arquivos sujos intocados — herança de terceiros).

## Passos
1. `cargo check -p insurgencia-cliente` → compila sem erros.
2. `cargo nextest run -p insurgencia-cliente --lib` → 63 testes passam (incluindo os 9 novos de escambo/monopólio).
3. `./verify.sh` → `ALL STAGES OK` (check + clippy + testes workspace + fmt).
4. 6 gates Python PASS: `check_sdd_completeness`, `check_work_order_dag`, `check_task_id_uniqueness`, `check_converge_append_only`, `hub_docs_gate`, `check_asset_manifest`.
5. Captura de tela do HUD (frame 240, `--minimizado`): `docs/evidencias/ciclo-145-escambo-monopolio-hud/hud-escambo-monopolio.png`.
6. Mídia didática MDMV: `docs/media/escambo-monopolio-hud/specs/visao-geral.html` + `out/visao-geral.png` (1400×900, logo MDMV).

## Superfícies de teste
- `crates/cliente/src/main.rs` — handlers e registros de sistema (via testes de lib + verify.sh).
- `crates/cliente/src/lib.rs` — funções puras expostas (9 testes unitários).
- `specs/145-escambo-monopolio-hud/` — spec/plan/tasks/analyze/converge/checklist (gate SDD).
- `.specify/assessments/`, `.specify/validations/`, `.specify/releases/` — SDD derived (gate SDD).
- `docs/evidencias/ciclo-145-escambo-monopolio-hud/` — captura real do cliente.
- `docs/media/escambo-monopolio-hud/` — mídia didática MDMV (HTML + PNG 1400×900).

## Flag de automatização
- Testes de lib: automatizados (`cargo nextest`).
- `./verify.sh`: automatizado.
- 6 gates Python: automatizados.
- Captura e mídia: geradas manualmente, verificadas por presença + dimensoes.

## Rollback
- Reverter o commit da feature (`crates/cliente/src/main.rs`, `crates/cliente/src/lib.rs`, `specs/145-...`, `.specify/...`, `docs/...`); sem migração nem estado persistido.

## Evidência esperada
- `verify.sh`: `ALL STAGES OK`.
- Testes lib: `63 tests run: 63 passed, 0 skipped`.
- 6 gates: `PASS` cada um.
- Captura PNG presente (cliente, quadro 240, janela minimizada).
- PNG 1400×900 + HTML presentes em `docs/media/escambo-monopolio-hud/`.
