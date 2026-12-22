# Evidence - elites (130)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/elites-130` · **Base**: `6c3e15b` (origin/dev)

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(elite_inicial)'`
   -> `PASS insurgencia-cliente testes::elite_inicial_marca_exatamente_um_guarda`; `Summary 1 test run: 1 passed, 46 skipped`; exit 0.
2. `cargo nextest run -p insurgencia-sim -E 'test(espalhar_rumores_confunde_area_e_elite_metade)'`
   -> `PASS insurgencia-sim::simulacao espalhar_rumores_confunde_area_e_elite_metade`; `Summary 1 test run: 1 passed, 280 skipped`; exit 0.
   - O teste agora usa `Mundo::adicionar_pnj_elite` (API pública) e afirma `elite` verdadeiro na elite e falso no comum; a duração segue 60 vs 120 ticks.
3. Gate completo (`./verify.sh`): roda no CI do ALVO no head do PR.

## Observações

- `adicionar_pnj` manteve o comportamento (elite falso); a API nova é aditiva.
- A composição (`PNJS_ELITE_INICIAIS = [1]`) vive no espelho do cliente: nenhum golden hash da `sim` mudou.

## 2026-12-22 - suítes completas (achado da ACR do 279)

- `cargo nextest run -p insurgencia-sim` -> `Summary 281 tests run: 281 passed, 0 skipped` (golden hashes estáveis; `adicionar_pnj` inalterado).
- `cargo nextest run -p insurgencia-cliente --lib` -> `Summary 47 tests run: 47 passed, 0 skipped` (inclui `elite_inicial_marca_exatamente_um_guarda`).
- O binário do cliente compila (`cargo clippy -p insurgencia-cliente --all-targets` limpo, 8m00s).
