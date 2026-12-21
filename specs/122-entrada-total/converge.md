# Converge: 122-entrada-total

Append-only.

## 2026-12-21 — implementação

- T001: `drenar_entrada` na lib do cliente (VecDeque -> FilaComandos, ordem preservada) com teste unitário.
- T002: sistema `encaminhar_entrada` em `PostUpdate`, só com `FilaJogador(Some)`.
- T003: `./verify.sh` → `ALL STAGES OK`, 412/412 testes (3 lentos), após corrigir 1 import, 1 lint de atributo duplicado e 1 lint de parâmetro.
- Desvio: falhas de compilação/lint corrigidas no ciclo. FR-122-001..005 cobertos; o efeito visual conectado é [NV].
