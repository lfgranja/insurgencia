# Implementation Plan (131)

## Abordagem

Nova crate `crates/modulo-cli` (bin `insurgencia-modulo`) sobre `insurgencia-contratos`: `novo` gera arquivos + manifesto selado; `selar` recalcula e confere.

## Arquivos

- `crates/modulo-cli/Cargo.toml`, `src/lib.rs` (lógica testável), `src/main.rs` (CLI), `tests/editor.rs`.

## Dependências

- `insurgencia-contratos`, `serde_json =1.0.140`, `sha2 =0.10.9`, `thiserror =2.0.21` (as mesmas versões do workspace).

## Riscos

- Novo membro no workspace: `cargo check --workspace` cobre; sem impacto no `sim`.
