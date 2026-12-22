# Evidence - canonicalizacao-nos (132)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/canonicalizacao-132` · **Base**: `6c3e15b` (origin/dev)

## Comandos e saídas observadas

1. `grep -n 'Nota de evolução' 'docs/GDD - Insurgência.md'`
   -> linha 1543 (nota inserida após o §16.4, antes do §16.5).
2. Texto antigo preservado: os critérios "Condição de vitória (escala do MVP)" seguem no GDD, agora marcados como histórico não normativo pela nota.
3. 6 gates Python (`sdd-completeness`, `work-order-dag`, `task-id-uniqueness`, `converge-append-only`, `hub-docs-gate`, `asset-manifest`): PASS (exit 0, 2026-12-22).
4. Agregado Rust: no CI do ALVO (mudança docs-only).
