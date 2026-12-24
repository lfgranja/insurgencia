# Feature Specification: PEER_ID dinâmico no cliente conectado (141)

**Branch**: `feature/141-peer-id-dinamico` (base `origin/dev = 5346cca`) · **Created**: 2026-12-24 · **Status**: Draft · **R1**: `go` · **Sessão**: `insurgencia - peer id dinamico`

**Rastreabilidade**: ROADMAP 2026-12-22, ressalva (ii). O servidor atribui o `peer_id` pelo link (`BemVindo { id }`); o cliente nunca escolhe identidade pelo payload. R6 N/A sob a constituição v1.2.2.

## User Scenarios

### US1 — Identidade do link exposta (P1)
`ClienteRede::id()` devolve `Some(id)` após o `BemVindo`; `EspectadorCompartilhado::id()` publica o último id atribuído (0 antes do primeiro `BemVindo`).

### US2 — Cliente usa o id local dinâmico (P1)
No modo conectado, `sincronizar_rede` atualiza o recurso `PeerLocal` com o id do servidor quando o snapshot já contém o jogador; todos os comandos, `mover`, HUD, `Espaço` (`sinalizar_sincronia`), rótulos de moldura, presença e sincronização de `seq`/`request_id` usam `peer.0`. No modo solo, `PeerLocal` permanece `PEER_ID_PADRAO = 1` e o rodízio de scaffold 1→2→3 segue.

### US3 — Fila de rede encaminha com o id local (P2)
`encaminhar_entrada` drena a fila de comandos com o `peer.0`; `sincronizar_sim` espelha a posição do jogador com o id local (2ª janela conectada enxerga o próprio jogador).

## Functional Requirements

- **FR-141-001**: `ClienteRede::id()` retorna `Option<u64>` lido de `EstadoCliente.id`.
- **FR-141-002**: `EspectadorCompartilhado` armazena `AtomicU64` e expõe `id() -> u64`.
- **FR-141-003**: `crates/cliente` define o recurso `PeerLocal` (default 1) e o atualiza em `sincronizar_rede` quando o id do servidor é > 0.
- **FR-141-004**: todos os usos de `PEER_ID` em sistemas Bevy passam por `peer: Res<PeerLocal>`; helpers puros recebem `peer_id: u64`. No conectado, `sinalizar_sincronia` (`Espaço`) sinaliza como `peer.0`; sole no solo mantém o rodízio de scaffold. Rótulos das molduras (`você`/`peer`), presença e marcadores 1/2 do minimapa seguem o peer local/snapshot real.
- **FR-141-005**: comportamento solo inalterado (`PeerLocal` = 1, mesma semeadura e hashes).

## Success Criteria

- **SC-141-001**: `cargo nextest run --workspace` verde (inclui `espectador_compartilhado_espelha_em_thread` com id 1).
- **SC-141-002**: `./verify.sh` ALL STAGES OK no worktree.
- **SC-141-003**: CI do ALVO verde no head exato do PR.
