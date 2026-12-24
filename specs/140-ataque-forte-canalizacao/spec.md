# Feature Specification: Ataque Forte com canalização de 1,2 s e recarga de 6 s (140)

**Branch**: `feature/140-ataque-forte-canalizacao` (base `origin/dev = 12ef353`) · **Created**: 2026-12-24 · **Status**: Draft · **R1**: `go` · **Sessão**: `insurgencia - ataque forte canalizacao`

**Rastreabilidade canônica**: GDD §16.3/§16.4 (`docs/GDD - Insurgência.md:1504,1537`). Todos os números são `[HIPÓTESE]`/protótipo (30 Hz: 36 ticks = 1,2 s; 180 ticks = 6 s); nenhum é promovido a cânone. R6 é N/A sob a constituição v1.2.2.

## User Scenarios

### US1 — Canalização de 1,2 s (P1)
O comando `atacar_forte` inicia uma canalização de 36 ticks no alvo a até 2 m; o dano só é aplicado no último tick. O Fôlego (30) é debitado no início e o atacante entra em combate.

**Acceptance Scenarios**:
1. **Given** atacante e alvo colocalizados a ≤2 m, **When** `atacar_forte` é aceito, **Then** `ataque_forte_ticks = 1`, `ataque_forte_alvo = Some(alvo)`, Fôlego debitado e a vida do alvo inalterada até o 36.º tick.
2. **Given** a canalização em curso, **When** completam 36 ticks, **Then** o alvo sofre `DANO_ATAQUE`, ambos entram em combate e `ataque_forte_recarga_ticks = 180`.

### US2 — Recarga de 6 s e recusa (P1)
Durante 180 ticks após completar a canalização, `ValidacaoComandos::validar` recusa `atacar_forte` com `CodigoRecusa::AtaqueForteEmRecarga`; após a recarga zerar, o comando é aceito novamente.

**Acceptance Scenarios**:
1. **Given** recarga ativa, **When** `atacar_forte` é validado, **Then** `Err(CodigoRecusa::AtaqueForteEmRecarga)`.
2. **Given** 180 ticks decorridos, **Then** `ataque_forte_recarga_ticks == 0` e a validação aceita.

### US3 — Cancelamento por movimento e hash (P2)
Mover cancela a canalização sem dano nem recarga; os três campos novos entram em `serializar_jogadores`/`hash_estado`.

**Acceptance Scenarios**:
1. **Given** canalização em curso, **When** o atacante se move, **Then** `ataque_forte_ticks == 0`, `ataque_forte_alvo == None`, o alvo não sofre dano e a recarga permanece zero.
2. **Given** dois mundos idênticos exceto `ataque_forte_ticks`, **Then** `hash_estado()` difere.

## Functional Requirements

- **FR-140-001**: `atacar_forte` inicia canalização de `TICKS_CANALIZACAO_ATAQUE_FORTE` (36) ticks no alvo; dano somente na conclusão.
- **FR-140-002**: conclusão aplica `DANO_ATAQUE`, marca combate e liga `RECARGA_ATAQUE_FORTE_TICKS` (180).
- **FR-140-003**: `validar_ataque_forte` recusa durante a recarga com `CodigoRecusa::AtaqueForteEmRecarga`.
- **FR-140-004**: mover, dano no atacante, morte do atacante ou do alvo, alvo fora de alcance e partida encerrada cancelam a canalização; atacante morto não valida nem inicia.
- **FR-140-005**: os novos campos são serializados em `serializar_jogadores`.

## Success Criteria

- **SC-140-001**: `cargo test --locked -p insurgencia-sim --test simulacao` verde (inclui `ataque_forte_canaliza_recarrega_e_cancela_ao_mover`).
- **SC-140-002**: `./verify.sh` ALL STAGES OK no worktree.
- **SC-140-003**: CI do ALVO verde no head exato do PR.
