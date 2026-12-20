# Analyze: 115-conexao-crate

**Fase**: analyze (read-only) · **Data**: 2026-12-20

| Requisito | Plano | Task | Status |
|---|---|---|---|
| FR-115-001 crate com protocolo + rede | Design | T001 | coberto |
| FR-115-002 reexport + CLI | Design | T001 | coberto |
| FR-115-003 sem regra/campo | Design | T001, T002 | coberto |
| FR-115-004 Cargo.lock | Design | T003 | coberto |
| FR-115-005 gate | Design | T004 | coberto |

## Riscos

- **R-1**: caminhos `crate::rede`/`insurgencia_servidor::rede` quebrariam sem o reexport; coberto.
- **R-2**: podar dependências cedo demais quebraria um uso não grepado; `cargo check --all-targets` e a suíte confirmam.
- **R-3**: nenhum comportamento do jogo muda.

## Constituição

PASS.
