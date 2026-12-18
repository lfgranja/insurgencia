# Analyze — consistência spec→plan→tasks (098, read-only)

- **FR-098-1 → plan (trigger/schedule) → T004**: trigger sem `paths:`, mais `schedule`; o agregador cobre o check obrigatório.
- **FR-098-2 → plan (changes) → T002**: shared versionado no script, default full para arquivo desconhecido, full em push/schedule.
- **FR-098-3 → plan (agregador) → T003**: `rust` = agregador `always()`, decisão por `needs` results; nome protegido preservado.
- **FR-098-4 → plan (gates) → T003**: `gates` inalterado.
- **FR-098-5 → plan (cache) → T004**: restore/save separados, sem `target/`.
- **FR-098-6 → plan (provas) → T006**: três canários com run IDs.
- **FR-098-7 → plan (Tier 4) → T003/T004**: nenhuma alteração de proteção/contexto/secrets.
- **Gaps**: nenhum FR sem task; T001/T005/T007–T009 são processo/evidência. R6 N/A (BF-007).
