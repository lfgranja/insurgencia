# Converge: 124-aceite-duas-partidas

Append-only.

## 2026-12-21 — implementação

- T001: `roteiro_vitoria()` extraído e reusado no teste de vitória.
- T002: `aceite_duas_partidas_consecutivas` (`#[ignore]`): duas partidas de vitória, a segunda com cliente modificado (forja real).
- T003: execução única `--run-ignored only` → PASS em 277,755 s (1 passed, 51 skipped).
- T004: `./verify.sh` → `ALL STAGES OK`, 413/413 testes (1 ignorado), após corrigir o fmt do teste.
- Desvio: 1 falha de fmt corrigida no ciclo. FR-124-001..005 cobertos.

## 2026-12-21 — ACR rodada 1 (PR 262) e correções

- Médio: comando documentado corrigido para `--run-ignored only`.
- Médio: evidência do gate colada (resumo real) e SC-124-002 referenciada.
- Baixo NÃO adotado (com evidência): `forjados_replicados == 0` na 2ª partida é incorreto - no mundo semeado a forja de `sinalizar_alavanca` no spawn é ACEITA e reseta a sequência (achado do ciclo 104, PR #210); a não captura pela forja já é implicada pela vitória legítima. Registrado, não corrigido.
- Baixos/nit: tasks marcadas, Status e docstring do renderer corrigidos.
