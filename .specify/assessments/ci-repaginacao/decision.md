# Decisão enxuta — ci-repaginacao (feature)

- **Slug**: ci-repaginacao
- **Decided**: 2026-12-18
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: GOVERNANÇA (CI/gate) com falso-verde evitado por prova de canário e consumidor nomeado (todo PR do repo). Sustentada por instrução obrigatória do SWE (INBOX de 2026-12-08). Anti-loop: o ciclo anterior foi IMPLEMENTAÇÃO (097); o teto é 1 GOVERNANÇA a cada 5.

**Escopo**: workflow `ci-gates.yml` com `changes` determinístico (domínios + conjunto shared⇒full), `rust-gate` condicional, `rust` agregador `if: always()` preservando o contexto protegido, cache por pool de confiança (restore em PR; save só em push; sem `target/`), run completo pós-merge e nightly agendado; baseline registrada (p50 5,1 min/PR). Sem tocar nomes de contexto, proteção, secrets ou deploy.

**Provas exigidas**: canário docs-only (pesado pulado, agregador verde), canário shared/domínio Rust (completo — o próprio PR), canário de vermelho plantado (agregador falha).

**Ramos**: specify/go. R6 N/A (BF-007). Sem UI: declaração no PR; mídia didática do fluxo.
