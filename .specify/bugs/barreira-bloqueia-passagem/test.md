# Test - barricada bloqueia passagem

- **Slug**: barreira-bloqueia-passagem
- **Data**: 2026-12-22
- **Resultado**: verified
- **Worktree**: `.specify/queue/worktrees/barreira-bloqueia-passagem` (base `origin/dev` `e456251`)

## Reprodução (pré-fix)

`cargo test -p insurgencia-sim --test simulacao barreira_` falhava: `ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((1.6, 0.0)))` retornava `Ok(())` com uma barreira ativa em `(1.0, 0.0)` e o jogador em `(2.6, 0.0)`.

## Verificação (pós-fix, comandos executados nesta worktree)

| Check | Comando | Resultado |
|---|---|---|
| Testes focados | `cargo test -p insurgencia-sim --test simulacao barreira_` | 2 passed, 283 filtrados |
| Suíte do `sim` | `cargo test -p insurgencia-sim` | 285 passed (3 suítes, 1.15 s) |
| Lint do `sim` | `cargo clippy -p insurgencia-sim --all-targets -- -D warnings` | No issues found |
| Gate completo | `./verify.sh` | ALL STAGES OK - 433 tests run, 433 passed, 1 skipped |

Saída do gate (2026-12-22): `verify.sh: stage 1/4 ok (18s)` · `stage 2/4 ok (33s)` · `stage 3/4 ok (1445s)` · `stage 4/4 ok (4s)` · `verify.sh: ALL STAGES OK`.

## Cobertura

- Entrar no raio de 1,5 m: recusado.
- Raspar a borda (extremos fora do raio, segmento cruzando): recusado.
- Rota ao redor sem cruzar o raio: aceita.
- Sair de dentro do raio: permitido; reentrar depois: recusado.
- Nenhum teste pré-existente dependia de atravessar barreira (285/285 continuam verdes).

## Não coberto (follow-up registrado)

- Expulsão por gás (`crates/sim/src/lib.rs:2024`) e `carga_piquete` (conjurador `2974`, vítima `2978`) movem jogador sem passar por `ValidacaoComandos::validar`.
- Movimento de PNJs não é bloqueado por barreira.
- A barreira é um ponto com PV, sem orientação de parede: o bloqueio usa raio (`[HIPÓTESE]`).
