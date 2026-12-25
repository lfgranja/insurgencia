# Intake — sincronia cooperativa do MVP com 2 peers

**Slug**: sincronia-mvp · **Data**: 2026-12-25 · **Sessão**: `INSURGENCIA - sincronia MVP 2 peers`
**Desvios**: rota curta (regra já decidida no GDD §16.3/§16.4; 1 eixo sequencial sem fan-out; define compacto, shape mínimo com ≥2 opções, decide integral).

## Fonte

- `docs/GDD - Insurgência.md:1494` (§16.3): o protótipo/MVP usa 2 jogadores em 2 placas na janela de 5 s; o Módulo de produção mantém 3 jogadores em 5 s.
- `docs/GDD - Insurgência.md:1503`: Ilha Meio — 2 jogadores nas 2 placas no protótipo (produção: 3).
- `docs/GDD - Insurgência.md:1524-1527` (§16.4): dois jogadores distintos nas duas placas em até 5 s capturam; um único jogador não captura; a regra de produção (3) permanece no Módulo base.
- `modulos/base/regras.cfg:1-7`: `required_players = 3` (produção; não lido pelo motor Rust).
- `crates/sim/src/lib.rs:2072-2115`: `registrar_sinalizacao_sincronia` usa `len() >= 3` em vez de 2.
- `crates/cliente/src/{lib,main}.rs`: HUD usa `3/3`, 3 pips e scaffold P3; rodízio solo 1→2→3.
- `docs/media/sincronia-rede/`, `docs/gas-escalonado-rede/` e specs 060/108/109: registro histórico do limiar 3 (não normativo para o MVP).
