# Plano 067 — Crítico da Ilha Meio

**Feature:** `067-critico-ilha-meio`
**Backlog:** BF-009a — crítico de ilhas e sutil a qualquer jogador (Ilha Industrial, GDD §8.3).
**Base:** `origin/dev = ca06cd5` (merge do ciclo 066).

## Sequência de entrega (estilo SDD, pela ordem normativa)

1. **Assess (intake → research → define → shape → decide):** ler o GDD §8.3 e o comportamento atual da Ilha Industrial; escolher entre "crítico como texto/HUD" (menor) e "crítico com efeito"; definir `go` apenas se o menor fecha FR-067-* sem efeito sobre winner/loot/pessoas.
2. **Specify:** escrever o contrato (comando, pré-condições, campos, visibilidade) e validar com a equipe se necessário (R3 máximo 3).
3. **Clarify:** responder até 3 dúvidas sobre escopo/phase/rejeição; se algo ficar pendente, registrá-lo explicitamente, não assumir.
4. **Plan:** detalhar como o crítico entra no `hash_estado` e na HUD, com os IDs FR/T mapeados em `tasks.md`.
5. **Checklist:** revisar como consumidor; sinalizar risks.
6. **Tasks:** `tasks.md` com T001..T004 + IDs FR/T, cada um com critério de fechamento.
7. **Analyze:** read-only, conferindo coerência antes da implementação.
8. **Implement:** commits incrementais na worktree própria; paths explícitos; convencional em pt-BR.
9. **Converge:** append-only; registrar a mutação no harness sem reescrever.
10. **Validate (R4):** `evidence.md` com roteiro executado (CLI/Cargo e, se disponível, captura do cliente); sem UI real, justificativa registrada.
11. **Release (R7):** SemVer + changelog com IDs FR/T e rollback.

## Desvios/NÃO fazer

- Não introduzir efeito sobre outras funções, vitória ou loot.
- Não inventar "sistema de moderação remota" neste ciclo.
- Não mesclar `main` nem deployar — competência exclusiva do SWE.
