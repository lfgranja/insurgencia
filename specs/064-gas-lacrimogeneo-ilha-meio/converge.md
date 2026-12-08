# Converge 064 — Gás lacrimogêneo na entrada escalonada da Ilha Meio

Registro append-only da convergência entre spec, plano e implementação.

## 2026-12-07T23:20Z — convergência pós-implementação

- **Spec/plano**: FR-064-1..8 cobertos por T001..T012.
- **Código**: `crates/sim/src/lib.rs` implementa memória escalonada, gás em
  décimos, expulsão, suspensão de Fôlego e hash.
- **Testes**: 133 no `simulacao` (127 + 6), 12 no CLI, 10 no cliente; nenhuma
  falha.
- **Desvio em relação ao plano**: nenhum requisito removido. A expiração da
  memória foi escrita de forma que o sinal tardio dentro de até 5 s ainda é
  punido, exatamente como descrito em FR-064-1; a contagem de ticks do teste
  confirma o limite.
- **Documentação**: `AGENTS.md` passa a descrever a punição; a frase antiga
  ("late signals start a fresh window") foi substituída pelo comportamento atual.
