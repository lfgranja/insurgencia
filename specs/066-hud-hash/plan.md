# Plan 066 — Hash canônico na HUD

## Abordagem

1. Adicionar `hash_curto(&str) -> String` em `crates/cliente/src/lib.rs`
   (recorte por `chars().take(12)`), com teste unitário no módulo `testes`.
2. Em `crates/cliente/src/main.rs`, acrescentar o campo `hash: String` a
   `DadosHud`, preenchido em `coletar_dados_hud` com
   `hash_curto(&simulacao.0.hash_estado())`.
3. Inserir a linha `Hash: {hash}` no `format!` de `texto_hud` e o argumento
   nomeado correspondente.

## Arquivos afetados

- `crates/cliente/src/lib.rs` — helper puro + teste.
- `crates/cliente/src/main.rs` — campo, coleta e formatação da HUD.
- `specs/066-hud-hash/`, `.specify/assessments|validations|releases/hud-hash/` —
  artefatos SDD.

## Testes

- Unitário em `lib.rs` para `hash_curto`.
- `cargo test -p insurgencia-cliente --lib`.
- `cargo check -p insurgencia-cliente --all-targets`.
- `cargo clippy`/`fmt` via `./verify.sh`.

## Riscos

- `hash_estado()` roda a cada atualização da HUD (SHA-256 sobre estado pequeno);
  custo desprezível para protótipo. Sem impacto em determinismo: é leitura pura.
