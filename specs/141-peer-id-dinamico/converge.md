# Converge (141) - append-only

- FR-141-001 → `ClienteRede::id()` em `crates/rede/src/rede.rs` (lê `EstadoCliente.id`).
- FR-141-002 → `EspectadorCompartilhado` publica `id: AtomicU64`; teste `espectador_compartilhado_espelha_em_thread` asserta `id() == 1`.
- FR-141-003 → recurso `PeerLocal` + `sincronizar_rede` grava `espectador.0.id()` quando > 0.
- FR-141-004 → sistemas usam `peer.0`; helpers puros recebem `peer_id`; nenhum `PEER_ID` restante (só `PEER_ID_PADRAO`).
- FR-141-005 → modo solo idêntico (`PeerLocal::default() == PeerLocal(1)`).
- Correção ACR r1: `solicitar_sincronia` no conectado usa `peer.0` (rodízio só no solo); rótulos das molduras, presença e marcadores 1/2 do minimapa seguem `PeerLocal`/snapshot real; ordem mundo→id no espectador e só troca `peer.0` quando o snapshot contém o id; testes puros `alvo_sincronia`, `conta_peer_na_presenca`, `rotulo_peer_moldura` (6 passed no bin).
