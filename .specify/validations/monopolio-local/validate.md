# Validate (R4) — monopolio-local

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-097-1..6)

- FR-097-1: token no registro (31), nível 3, bloqueio por silêncio e destino obrigatório `[EV]` (testes de whitelist em `sim`/`servidor`).
- FR-097-2: recusas exatas `SaldoInsuficiente`, `FolegoInsuficiente`, `DestinoInvalido` (fora de alcance/ponto inexistente/sem destino), `MonopolioEmRecarga` antes de `MonopolioAtivo` `[EV]`.
- FR-097-3: débito de 30 Ouro e 30 Fôlego, recarga de 540 ticks, 240 ticks de monopólio, +40 de Ouro (8 × 5) e liberação do ponto `[EV]`.
- FR-097-4: coleta bloqueada para o segundo jogador e permitida ao dono `[EV]`.
- FR-097-5: o hash muda com monopólio no ponto e com recarga do jogador `[EV]`.
- FR-097-6: uma ativação por jogador por tick (dois pontos no mesmo tick) `[EV]`.

## Gates desta rodada

- `./verify.sh` na worktree: `ALL STAGES OK` (329/329 testes) `[EV]` 2026-12-18.
- 5 gates Python: PASS (92 specs, 0 gaps; DAG 92/892/341/0; IDs 0 duplicados; converge 71 baselined; hub-docs 0/0) `[EV]` 2026-12-18.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
