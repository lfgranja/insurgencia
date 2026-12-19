# Validate (R4) — oficina-de-campo

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-102-1..10)

- FR-102-1..4: tokens, níveis, silêncio, guardas e canalização `[EV]` (testes do `sim`).
- FR-102-5: Bandagem com débito e cura limitada `[EV]`.
- FR-102-6: Alavanca com buff e bônus no Nó `[EV]`.
- FR-102-7: Ração com buff e limiar efetivo `[EV]`.
- FR-102-8: expiração da banca `[EV]`.
- FR-102-9: hash `[EV]`.
- FR-102-10: cota por tick `[EV]`.

## Gates desta rodada

- `./verify.sh`: ALL STAGES OK `[EV]` 2026-12-19.
- 6 gates Python: PASS `[EV]`.

## Implementação (2026-12-19) — aprovado

- FR-102-1..4: tokens, nível, silêncio, guardas e canalização `[EV]` (11 testes).
- FR-102-5..7: três itens com débito e efeito exatos `[EV]`.
- FR-102-8..10: expiração, hash e cota por tick `[EV]`.
- Gate: `./verify.sh` ALL STAGES OK (274 testes do sim) e 6 gates Python PASS `[EV]`.
