# Roteiro de testes — hud-hash

## Escopo

FR-066.1/2/3, CA-066.1/2/3. Superfície: CLI (`cargo`) e HUD do cliente
(observável por texto; sem captura de UI obrigatória nesta máquina headless).

## Pré-condições

- Worktree limpa em `feature/066-hud-hash`.
- Toolchain Rust do `rust-toolchain.toml`.

## Passos

1. `cargo test -p insurgencia-cliente --lib` — esperado: inclui
   `hash_curto_limita_a_doze_caracteres` e todos os demais verdes.
   Automatizável: sim.
2. `cargo check -p insurgencia-cliente --all-targets` — esperado: sem erros.
   Automatizável: sim.
3. `./verify.sh` — esperado: `verify.sh: ALL STAGES OK`.
   Automatizável: sim.
4. Inspeção do texto da HUD (`texto_hud`) via revisão de código/`grep`:
   linha `Hash: {hash}` presente e argumento ligado a `dados.hash`.
   Automatizável: parcial (grep); observação visual dispensada por ausência de
   display no ambiente.

## Rollback

`git revert` do commit único do ciclo; nenhum estado persistente é alterado.
