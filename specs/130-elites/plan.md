# Implementation Plan (130)

## Abordagem

API aditiva no `sim` + helper puro e testado na lib do cliente; composição no espelho do cliente (não muda o estado semeado pela sim).

## Arquivos

- `crates/sim/src/lib.rs`: `adicionar_pnj_elite` e `inserir_pnj` privado.
- `crates/cliente/src/lib.rs`: `PNJS_ELITE_INICIAIS`, `elite_inicial`, testes.
- `crates/cliente/src/main.rs`: seed dos `PNJS_INICIAIS`.
- `crates/sim/tests/simulacao.rs`: teste de rumores via a API nova.

## Riscos

- Hash: a composição não entra em `semear_espelho_local`; só o espelho do cliente marca elite, então nenhum golden da sim muda.
