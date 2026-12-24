# Plan (141) — PEER_ID dinâmico

## Abordagem

1. `crates/rede/src/rede.rs`: `ClienteRede::id() -> Option<u64>` lê `EstadoCliente.id`.
2. `crates/rede/src/espectador.rs`: `id: Arc<AtomicU64>` atualizado na thread (`cliente.id()`); `pub fn id(&self) -> u64`.
3. `crates/cliente/src/main.rs`:
   - `PEER_ID_PADRAO = 1` substitui o `const PEER_ID`;
   - recurso `PeerLocal(u64)` (Default = `PEER_ID_PADRAO`), inserido no `App`;
   - `sincronizar_rede` recebe `mut peer: ResMut<PeerLocal>` e grava `espectador.0.id()` quando > 0;
   - sistemas Bevy ganham `peer: Res<PeerLocal>` e usam `peer.0`; helpers puros ganham `peer_id: u64` e os call sites passam `peer.0` (`jogador_e_artesao`, `destino_escudo`, `canalizacao_atual`, `texto_progresso`, `texto_critico`, `coletar_dados_hud`, `texto_hud`, `criar_molduras_peers`, `criar_widgets_hud`);
   - `sincronizar_canalizacao` e `atualizar_texto` ganham `peer: Res<PeerLocal>` para os helpers.
4. Teste: assertar `espectador.id() == 1` em `espectador_compartilhado_espelha_em_thread`.

## Arquivos

- `crates/rede/src/rede.rs`, `crates/rede/src/espectador.rs`
- `crates/cliente/src/main.rs`
- `crates/servidor/tests/rede.rs`
