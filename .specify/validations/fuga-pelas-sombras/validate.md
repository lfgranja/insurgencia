# Validação R4 — fuga-pelas-sombras (068)

**Veredito: aprovado.** Gate autoritativo do ALVO executado ao vivo na worktree própria `.specify/queue/worktrees/ciclo-068-fuga-sombras` (branch `feature/068-fuga-pelas-sombras`, código `34bb1ea`):

- `./verify.sh` → `ALL STAGES OK`, **216 testes** (check → clippy `-D warnings` → nextest → fmt `--check`), 2026-12-11.
- Roteiro executado (`.specify/validations/fuga-pelas-sombras/evidence.md`): válida 90/150, recusas tipadas, decaimento, quebra ×2 ramos, determinismo, sondas CLI de recusa por nível/destino.
- 5 gates Python PASS neste ciclo (saídas na evidence).

**R4 aprovado; R7 pode ser promovido.** Permanecem **[NV]**: CI remoto no head exato do PR, captura visual da HUD, ACR independente (etapa própria do PR).

R6: N/A/bloqueado pela constituição v1.2.2 (sem adaptador; BF-007) — nenhuma issue simulada.
