# Implementation Plan: Ouro do time e Escambo

**Branch**: `feature/096-ouro-escambo` | **Date**: 2026-12-18

## Technical Context
- Rust 1.99.1 (pin do repo), workspace com `sim` (arquivo único ~5.5k linhas), `servidor`, `cliente`, `contratos`, `exportacao`, `metricas`.
- Sem rede, sem banco, sem async no caminho do `sim`.

## Constitution Check
- Determinismo: `BTreeMap`/`BTreeSet`, inteiros `i64`, hash SHA-256 canônico — OK.
- `#![forbid(unsafe_code)]` + `#![deny(clippy::pedantic)]`, sem `unwrap` de produção — OK.
- pt-BR em nomes/comentários/docs; testes de integração via API pública — OK.
- Nenhuma regra canônica nova: valores canônicos citados do GDD; hipóteses marcadas.

## Design
- `Mundo.ouro: i64` (reserva do time), inicializado em 0, serializado no hash.
- `Jogador.escambo_recarga_ticks: i64`, serializado no hash do jogador, decrementado por tick.
- Dois tokens em `ACOES_PERMITIDAS`; `RecursoEscambo` interno seleciona o crédito.
- `validar_escambo(mundo, jogador, destino)` reaproveita `ponto_coleta_id_em_ponto` e `dentro_do_alcance`.
- `aplicar_escambo` valida, limita 1 por jogador/tick, debita e credita.
- `atacar_pnj` credita Ouro quando `aplicar_dano_a_pnj` retorna abate.

## Project Structure
- `crates/sim/src/lib.rs`: constantes, campo no `Mundo`/`Jogador`, hash, dispatch, validação, método.
- `crates/sim/tests/simulacao.rs`: 7 testes novos.
- `crates/servidor/tests/cli.rs`: contagens 30/23.

## Risks
- Mudança de hash (esperada): nenhum literal dourado no `sim`; testes comparam hashes dinamicamente.
- Valores de Fôlego/recarga são do GDD §10.7; execução 0,5 s adaptada.
