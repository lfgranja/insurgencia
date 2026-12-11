# Plano 069 — Resiliência do Camponês

**ID:** `069-resiliencia-campones` · **Backlog:** BF-002 (Camponês E, GDD §10.5) · **Decisão:** `decision.md` (`Veredito: go`, 162/3125).

## Entregáveis

- `crates/sim/src/lib.rs`: `VIDA_MAXIMA` (+ init usando-a); constantes de taxa/alcance; campo `resiliencia_ticks` em `Jogador` (+ hash/init); `avancar_resiliencia` em `fase_finish` após `regenerar_folego` (guarda de gás espelhada); proximidade de ponto via `dentro_do_alcance` sobre `pontos_coleta`.
- Testes no sim: base 1/15, aura 1/6 (limiar 4 m), nível 2/morto/gás sem acúmulo, teto 100 sem burst, durante coleta, determinismo/hash-isolation do campo.
- Evidência: roadmap/evidence/validate (R4) → release (R7), `converge.md` 1ª entrada, nota em `STATE.md`, baseline de converge +1.

## Fronteiras e riscos

- **Risco principal:** regeneração base (nível ≥3) tocar asserts históricos de `vida`. O `analyze.md` roda a suíte com o desenho completo e conta falhas atribuíveis; se forem em massa, reduz para só-aura (desvio na spec) antes de seguir.
- Sem token: whitelist/hash de comandos inalterados; só o campo novo muda hashes absolutos de estados com jogadores nível ≥3 feridos (contagem de testes deve permanecer 220 se nenhum assert absoluto quebrar — verificar).
- R6 N/A (BF-007).
