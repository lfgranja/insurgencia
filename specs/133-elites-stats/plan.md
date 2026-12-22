# Implementation Plan (133)

- `crates/sim/src/lib.rs`: `PV_PNJ_ELITE = PV_PNJ * 2`, `MULTIPLICADOR_DANO_ELITE = 2`; `inserir_pnj` usa o PV da elite; `fase_ataque_pnjs` multiplica o dano por PNJ.
- `crates/sim/tests/simulacao.rs`: teste comparativo entre mundos.
- Sem migração e sem campo novo no `Pnj` (hash inalterado).
