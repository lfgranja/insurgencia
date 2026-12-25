# Converge (144) — append-only

- FR-144-001 → `crates/sim/src/lib.rs`: `pub const SINALIZADORES_SINCRONIA: usize = 2;` e `>= SINALIZADORES_SINCRONIA` em `registrar_sinalizacao_sincronia`.
- FR-144-002 → docs do `sim` atualizados (`TICKS_JANELA_SINCRONIA`, `avancar_sincronias`, `registrar_sinalizacao_sincronia`), citando GDD §16.3/§16.4 e produção em `modulos/base/regras.cfg` não executada.
- FR-144-003 → `crates/sim/tests/simulacao.rs`: `dois_sinais_de_sincronia_iniciam_desafio`, `peer_repetido_nao_inicia_sincronia`, `segundo_sinal_espacado_dentro_da_janela_inicia`, `terceiro_peer_apos_inicio_nao_inicia_nova_sincronia`, `jogador_silenciado_nao_sinaliza_sincronia`.
- FR-144-004 → `crates/servidor/tests/rede.rs`: `dois_peers_distintos_iniciam_sincronia`, `terceiro_peer_nao_inicia_segunda_sincronia`, `entrada_pingada_aplica_gas_na_rede` (2 clientes).
- FR-144-005 → `crates/cliente/src/lib.rs` e `crates/cliente/src/main.rs`: constante importada, HUD `x/2`, 2 pips, sucesso `2/2`, rodízio solo 1↔2, scaffold `PEER_SINAL_3` removido.
- FR-144-006 → capturas reais em `docs/evidencias/ciclo-144-sincronia-mvp/`, mídia em `docs/media/sincronia-mvp/`, evidência de gate em `.specify/validations/sincronia-mvp/{validate,evidence}.md`.
- R6 N/A; R4 antes de R7 (`release.md`).
