# Plan (144) — sincronia cooperativa do MVP com 2 peers

## Abordagem

1. `crates/sim/src/lib.rs`: constante `SINALIZADORES_SINCRONIA = 2`, docs e condição de início; sem mudar `TICKS_JANELA_SINCRONIA` nem estrutura/hash do estado.
2. `crates/sim/tests/simulacao.rs`: adaptar `dois_sinais_de_sincronia_iniciam_desafio` e `jogador_silenciado_nao_sinaliza_sincronia`; adicionar `peer_repetido_nao_inicia_sincronia`, `segundo_sinal_espacado_dentro_da_janela_inicia` e `terceiro_peer_apos_inicio_nao_inicia_nova_sincronia`.
3. `crates/servidor/tests/rede.rs`: `dois_peers_distintos_iniciam_sincronia`, `terceiro_peer_nao_inicia_segunda_sincronia`; `entrada_pingada_aplica_gas_na_rede` com 2 clientes (5 e 200).
4. `crates/cliente/src/lib.rs`: importar `SINALIZADORES_SINCRONIA`; `linha_sincronia_hud` com `x/2` e `concluida (2/2)`; teste atualizado + clamp.
5. `crates/cliente/src/main.rs`: importar constante; `SINCRONIA 0/2`, `0..SINALIZADORES_SINCRONIA` pips, rótulos `x/2`/`2/2`; rodízio solo 1↔2; remover scaffold `PEER_SINAL_3` e posição; testes de presença/rodízio atualizados.
6. Capturas reais antes (base `fa9d10e`) e depois (branch 144) via cópia descartável headless em `~/.cache/cap144`, sem janela; versionar PNGs + `evidence.md` em `docs/evidencias/ciclo-144-sincronia-mvp/`.
7. Mídia didática MDMV (3 PNGs 1400×900 + `render.py`) em `docs/media/sincronia-mvp/`; artefatos SDD/validação/release; gate e PR.

## Arquivos

- `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `crates/servidor/tests/rede.rs`
- `crates/cliente/src/lib.rs`, `crates/cliente/src/main.rs`
- `docs/evidencias/ciclo-144-sincronia-mvp/`, `docs/media/sincronia-mvp/`
- `specs/144-sincronia-mvp/`, `.specify/assessments|validations|releases/sincronia-mvp/`, baseline de `converge.md`
