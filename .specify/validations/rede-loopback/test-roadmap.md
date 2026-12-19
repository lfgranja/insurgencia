# Test roadmap — rede-loopback (100)

- **Escopo**: ciclo de especificação (sem código de produto); o roteiro de aceitação da fatia pertence ao ciclo de implementação.
- **Pré-condições**: worktree sobre `origin/dev`; nenhum serviço externo.
- **Passos**:
  1. 6 gates Python: SDD completeness, work-order DAG, task-id uniqueness, converge append-only, hub docs, asset manifest.
  2. Revisão da spec contra `checklists/requirements.md`.
  3. Consistência spec→plan→tasks em `analyze.md`.
- **Superfícies**: `specs/100-rede-loopback/`, `.specify/{assessments,validations,releases}/rede-loopback/`, `docs/media/feature-100/`.
- **Automatização**: gates determinísticos; revisão documental manual.
- **Rollback**: reverter o commit; nenhum runtime, migração ou dependência alterada.
