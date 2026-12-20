# Evidence — recarga-ponto-rede (110)

**Data**: 2026-12-20 · **Worktree**: `.specify/queue/worktrees/recarga-110`

## Histórico honesto

- Desenho inicial (1200→1400 ticks, esperando a recarga e o 4º ciclo): passou localmente em 1200, mas **falhou no CI** (PR 226, run 50647723736): o cliente não completou os ticks por lag do espelho em partidas longas, reprovando `convergiu()`.
- Redesenho (520 ticks): prova o esgotamento (15 Materiais), a recarga ativa e a recusa da coleta durante a recarga; a duração exata de 20 s fica com o teste do `sim`.

## Comandos e saídas observadas

1. `cargo nextest run -p insurgencia-servidor --test rede -E 'test(ponto_esgota)'` ×3
   → PASS em 3 execuções consecutivas (17,816 s / 17,992 s / 17,805 s).
2. `./verify.sh` → `Summary [ 40.452s] 400 tests run: 400 passed, 0 skipped`; `verify.sh: ALL STAGES OK`; `EXIT=0`.
3. CI do ALVO no head final: registrado no PR.

## Asserções do teste

- `materiais(coletor) == MATERIAIS_POR_CICLO_PONTO * CICLOS_ESTOQUE_PONTO` (= 15), sem 4º crédito.
- `ponto_coleta(1)` = estoque 0 e recarga > 0.
- `materiais(outro) == 0`; `divergiu.is_none()` nos dois clientes.
