# Decision — ataque_forte: canalização 1,2 s + recarga 6 s

- **Verdict**: go
- **Go scope**: full para a fatia declarada (`atacar_forte` no `sim`)
- **Conditions**: nenhuma

## Handoff

- **Problema**: `atacar_forte` sem os 1,2 s de canalização e os 6 s de recarga do GDD §16.3/§16.4.
- **Conceito recomendado**: Opção A — canalização automática por tick + recarga, com recusa tipada.
- **Dentro**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`.
- **Fora**: cliente, rede, contratos, GDD, ADRs, stack/CI.
- **Sucesso**: dano só ao completar 36 ticks; recusa `AtaqueForteEmRecarga` durante 180 ticks; mover cancela; hash cobre os novos campos; `./verify.sh` verde.
- **Unknowns carregados**: dano 10 continua `[HIPÓTESE]` (2× o dano base de 5 do protótipo); nenhum número promovido a cânone.
