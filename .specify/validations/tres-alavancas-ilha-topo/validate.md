# Validação (R4) — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Branch**: `feature/063-tres-alavancas-ilha-topo` · **Âncora**: `origin/dev = ca06491` · **Veredito**: aprovado (local), condicionado ao green remoto do PR para merge.

## Critérios de sucesso

| SC | Evidência | Estado |
|:--|:--|:--|
| SC-001 — hash cobre alavancas/desafios | `sequencia_correta_captura_a_ilha` compara hash antes/depois; serialização ordenada por `BTreeMap` | PASS |
| SC-002 — 127 testes na sim | `cargo test -p insurgencia-sim --test simulacao` → 127 passed | PASS |
| SC-003 — clippy e fmt | `clippy -D warnings` limpo; `cargo fmt --all` aplicado | PASS |
| SC-004 — cliente compila | `cargo check -p insurgencia-cliente --all-targets` → Finished | PASS |
| SC-005 — gates Python | cinco gates PASS (após criar validação/release) | PASS |

## Cobertura das regras

- Recusa de alcance e preservação de monotônicos: `sinalizar_alavanca_fora_de_alcance_e_recusado`,
  `sinalizar_alavanca_fora_de_alcance_nao_avanca_monotonicos`.
- Captura e persistência da ilha: `sequencia_correta_captura_a_ilha` (inclui 5 ticks sem Súdito).
- Erro de ordem: `alavanca_fora_de_ordem_reinicia_a_sequencia`.
- Janela de 8 s: `janela_de_oito_segundos_reinicia_progresso`.
- Limite de 45 s: `limite_de_quarenta_e_cinco_segundos_reinicia_o_desafio`.

## R4

Aprovado no escopo local. O merge em `dev/` exige ainda CI verde observado no head exato do PR,
roteiro reexecutado e ACR independente, conforme 0.2/0.3/0.4. Nenhuma captura de tela foi produzida;
a HUD e a tecla `L` foram verificadas por inspeção e compilação, não visualmente — `[NV]` visual.
