# Plan — 098 Repaginação de CI/CD

**Base**: `origin/dev` `c0339c6` · **Branch**: `feature/098-ci-repaginacao`

## Superfície de código

- `.github/workflows/ci-gates.yml` (único arquivo executável tocado):
  - `changes`: checkout `fetch-depth: 0`; em PR calcula a lista de arquivos (`git diff origin/<base>...head`) e classifica com o script da **base** (nunca do head); push/schedule ⇒ `rust=true` sem lista.
  - `rust-gate`: `needs: changes`, `if: needs.changes.outputs.rust == 'true'`; instala libs de sistema + toolchain 1.99.1 + `./verify.sh` (com restore de cache cargo, save só em push).
  - `rust`: agregador `needs: [changes, rust-gate]`, `if: always()`; falha se `changes != success` ou `rust-gate ∉ {success, skipped}`.
  - `gates`: inalterado (sempre).
  - `on.schedule`: cron diário (`0 6 * * *`).
- Classificação de domínio (`scripts/ci/classificar_dominios.py`, versionado e com self-test):
  - shared/full: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `verify.sh`, `.github/**`, `scripts/ci/**`, `crates/**`.
  - não-Rust (pode pular): `docs/**`, `specs/**`, `.specify/**`, `assets/**`, `tools/**`, `modulos/**`, `nucleo/**`, `ferramentas/**`, `tests/**`, `logs/**`, `*.md`, `LICENSE`, `COPYRIGHT.txt`, `icon.svg*`, `project.godot`, `Makefile`, `manifesto.json`, `.editorconfig`, `.gitattributes`, `.gitignore`.
  - qualquer outro ⇒ full (default seguro).
- Cache: `actions/cache/restore@v4` para `~/.cargo/registry` e `~/.cargo/git` (chave por SO + `Cargo.lock` hash); `actions/cache/save@v4` só quando `github.event_name == 'push'`. Sem `target/` (pool de confiança/determinismo).

## Provas
- Shared: este PR (toca `.github/**`) ⇒ `rust-gate` executado.
- Docs-only: canário em branch derivada deste ciclo com um commit só de docs ⇒ `rust-gate` skipped e `rust` success.
- Vermelho plantado: canário com teste Rust quebrado ⇒ `rust-gate` failure e `rust` failure; PR fechado sem merge.
- Push pós-merge ⇒ run completo.

## Testes locais
- Sintaxe do YAML validada com parser Python (`yaml`/`ruby -ryaml` indisponível ⇒ `python3 -c 'import yaml'` checar).
- Classificação de domínio testada em tabela de fixtures (docs-only⇒false; shared⇒true; desconhecido⇒true) executando o script com entradas fixas.

## Riscos
- Falso-verde do agregador ⇒ mitigado pelo canário de vermelho antes do merge.
- Cache compartilhado entre pools ⇒ save só em push.
