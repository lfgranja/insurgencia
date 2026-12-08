# Plan 064 — Gás lacrimogêneo na entrada escalonada da Ilha Meio

## Arquitetura da mudança

- `crates/sim/src/lib.rs`
  - Constantes: `TICKS_MEMORIA_ESCALONADA`, `DANO_GAS_LACRIMOGENEO`,
    `TICKS_GAS_LACRIMOGENEO`, `GAS_DECIMOS_COM_ESCUDO`,
    `POSICAO_EXPULSAO_SINCRONIA`.
  - `Mundo`: `sinalizadores_escalonados`, `escalonada_ticks_restantes`.
  - `Jogador`: `gas_lacrimogeneo_ticks`, `gas_lacrimogeneo_decimos`.
  - `avancar_sincronias`: memoriza tentativa incompleta e expira a memória.
  - `registrar_sinalizacao_sincronia`: detecta entrada escalonada antes de abrir
    janela.
  - `aplicar_gas_lacrimogeneo`, `avancar_gas`: dano em décimos pela rota única,
    expulsão e sinais.
  - `avancar_tick`: chama `avancar_gas` após `avancar_sincronias`.
  - `regenerar_folego`: suspende enquanto `gas_lacrimogeneo_ticks > 0`.
  - Hash: jogadores com os dois campos novos; mundo com memória escalonada.
- `crates/cliente/src/main.rs`: `DadosHud.gas_lacrimogeneo_ticks` e linha da HUD.
- `crates/sim/tests/simulacao.rs`: seis testes novos e atualização de
  `sinal_apos_janela_expirada_nao_inicia`.
- `AGENTS.md`, `docs/PROGRESSO.md`, `.specify/memory/STATE.md`,
  `.specify/feature.json`.

## Fluxo no tick

```
avancar_sincronias  (memoriza/expira tentativa)
avancar_gas         (dano por segundo, expulsão)
avancar_vandalismos
fase_skills         (sinalizar_sincronia pode disparar gás)
```

## Contratos

- Nenhum token novo em `ACOES_PERMITIDAS`; `CodigoRecusa` inalterado.
- Sinais novos: `gas_lacrimogeneo:<tick>`, `expulsao:<peer>:<tick>`.
- Testes: `cargo test --locked --workspace`; gate `./verify.sh`.

## Riscos

- Mudança de comportamento documentada em `AGENTS.md`; mitigada por teste e nota.
- Soma de dano em décimos: coberto por `escudo_reduz_gas_em_15_por_cento`.
