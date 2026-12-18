# Requirements checklist — 098

- [x] Spec descreve comportamento e critérios de aceitação, não implementação.
- [x] Cada FR tem prova correspondente (canários, inspeção ou gate).
- [x] Nomes de contexto required/proteção/secrets/deploy declarados como intocáveis (Tier 4).
- [x] Filtro `paths:` no trigger explicitamente proibido.
- [x] Default seguro: arquivo não classificado ⇒ run completo.
- [x] Cache por pool de confiança (save só em push, sem target).
- [x] Baseline registrada (p50 5,1 min/PR, 40 runs, 2026-12-18).
- [x] Nenhum item depende de R6 (não executável, BF-007).
