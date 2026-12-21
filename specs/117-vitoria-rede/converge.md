# Converge: 117-vitoria-rede

Append-only.

## 2026-12-20 — implementação

- T001: `ServidorRede::vitoria()`.
- T002: `vitoria_completa_na_rede` (3900 ticks).
- T003: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` → 53 testes, 53 passaram (2 lentos).
- T004: `./verify.sh` → `ALL STAGES OK`, 405/405 testes (2 lentos).
- Desvio: nenhum. FR-117-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 246) e correções

- ALTO: teto de passos do servidor elevado para 1.000.000 (margem real, ainda finita).
- Médios: alegações corrigidas - o servidor NÃO encerra na vitória (usa `convergiu()`); mover limpa o alvo e pausa o canal (não reinicia); margens ampliadas para ~70 ticks (TICKS 4000).
- Baixos/nit: tasks, Status, docstring do renderer; `ResultadoPartida` pelo import.
- Reeexecução: teste único PASS (136,814 s); `./verify.sh` → `ALL STAGES OK`, 405/405.
