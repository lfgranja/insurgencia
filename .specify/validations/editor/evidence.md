# Evidence - editor (131)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/editor-131` · **Base**: `6c3e15b` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-modulo-cli --no-fail-fast`
   -> `Summary 5 tests run: 5 passed, 0 skipped` (exit 0): novo válido/selado, recálculo após mudança, preservação de campos, exemplo (hash `b2c11e6d…` preservado), manifesto ausente.
2. `cargo clippy -p insurgencia-modulo-cli --all-targets -- -D warnings`
   -> sem warnings.
3. `cargo fmt --all` aplicado.
4. Gate completo (`./verify.sh`): no CI do ALVO no head do PR.

## Observações

- O fixture `modulos/exemplo` é lido de `../../modulos/exemplo` a partir da crate (corrigido de um `..` a mais na primeira execução, que falhou e foi pega pelo log do nextest).
- Nenhum arquivo do `sim` foi tocado; a crate só depende de `insurgencia-contratos` + sha2/serde_json/thiserror.
