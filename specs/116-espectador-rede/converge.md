# Converge: 116-espectador-rede

Append-only.

## 2026-12-20 — implementação

- T001/T002: `sem_comandos` no `EstadoCliente`, `ClienteRede::novo_espectador` e `mundo()` em `crates/rede/src/rede.rs`.
- T003: `espectador_espelha_sem_enviar_comandos` em `crates/servidor/tests/rede.rs`.
- T004: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 52 testes, 52 passaram (1 lento).
- T005: `./verify.sh` → `ALL STAGES OK`, 404/404 testes (1 lento) após corrigir 1 lint `if_same_then_else`.
- Desvio: 1 falha de lint no primeiro gate, corrigida no ciclo (ramos fundidos). FR-116-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 243) e correções

- Baixos: `assert_ne!(resultado.id, 0)`; spec corrigida (comando de teste existente; variante com token removida; Status).
- Tasks marcadas; redação do doc ajustada ("comandos de jogo"; o handshake continua).
- Nit (flag pós-construção): mantido, com rationale - evita mais um parâmetro no `construir`.

## 2026-12-20 — correção do registro (ACR do PR 244)

- O `assert_ne!(resultado.id, 0)` registrado acima não havia sido aplicado (replace silencioso sobre texto reformatado). Aplicado de fato em `crates/servidor/tests/rede.rs` e verificado (`grep`); teste reexecutado: PASS.
